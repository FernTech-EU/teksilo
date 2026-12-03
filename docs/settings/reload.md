<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# Reloadable

`Reloadable` — the contract a (separately-built) file watcher uses to
push a peer process's write into live state.

## Public functions

### `Reloadable`

| Returns | Function |
| ---: | :--- |
| | **Methods** |
| `&Path` | [`path()`](#reloadable-path) |
| `Result<bool, SettingsFileError>` | [`reload_from_disk()`](#reloadable-reload_from_disk) |

## Detailed description

Every persisted type in this crate is cross-process safe on the *write*
side (see `flush.rs`'s `Patch` design): a write always merges against
whatever is on disk, under a lock. That alone is not enough — a process
that loaded its state once and never looks again will not notice a peer's
write until it happens to mutate something itself. `Reloadable` is the
*read* side of the same story: a way for an external watcher (inotify /
FSEvents / ReadDirectoryChangesW, wired up outside this crate) to say
"the file changed, go look," without needing to know anything about the
concrete type it's reloading.

#### The self-write-suppression contract

A naive implementation would feed back into itself: this process writes
`general.toml`, the watcher notices *that very write* a few milliseconds
later, and calls `reload_from_disk()` — which had better be a cheap no-op,
not a full re-parse-and-notify cycle (and, worse, must never re-apply our
own value as if it were a peer's newer one, which could bounce a
just-superseded value back into a live `Signal` between the user's edit
and the debounced write landing).

Every implementation therefore layers two checks, cheapest first:

1. **Fingerprint check.** Each implementor records a fingerprint of the
   file's bytes (`file::DiskFingerprint`) as of the last time it read
   them into its live state, or wrote exactly the bytes it holds (a
   `SettingsFile`'s locked write). If the file's bytes are still those,
   `reload_from_disk` returns `Ok(false)` without parsing anything. A
   write of our own that merged a peer's change is never recorded this
   way, since the live state has not taken that change in yet.

   The fingerprint is of the content, not the `(mtime, len)` pair it
   replaced: a peer can rewrite a file with the same length within one
   tick of the file system's clock (a few milliseconds on ext4, about
   16 on NTFS, a second on HFS+, two on FAT), and a reload trusting that
   pair missed the change for good.
2. **Content backstop.** If the bytes did change, the file is parsed
   and compared *by value* against what's already live. Only a genuine
   difference is pushed into signals / models; `Ok(false)` is returned,
   again touching nothing, when the value is unchanged (the echo of our
   own write, or a peer rewriting the same values).

Implementors: `crate::SettingsFile`, `crate::SettingsStore`,
`crate::PersistedListModel`, `crate::WindowStateService`.

## API reference

📖 [Full rustdoc API for this module](https://docs.rs/teksilo-settings/latest/teksilo_settings/index.html)

<a id="reloadable"></a>

## `pub trait Reloadable`

**Import:** `use teksilo::settings::Reloadable;`

A persisted type that can be told "the file may have changed on disk —
go look," and will push any genuinely new content into its live
signals/models.

This is the hook a file-system watcher calls when it observes a write to
one of this crate's managed files. It is deliberately decoupled from any
particular watcher implementation (inotify, kqueue, ReadDirectoryChangesW)
— this crate only defines the contract; wiring an actual watcher onto it
is a separate concern (a file-watcher module built on top of this trait).

```rust
pub trait Reloadable { /* associated items below */ }
```

### Associated items

<a id="reloadable-path"></a>

#### `fn path(&self) -> &Path;`

The file this instance reads from and writes to. A watcher uses this
to know which path to associate with which `Reloadable` handle.

<a id="reloadable-reload_from_disk"></a>

#### `fn reload_from_disk(&self) -> Result<bool, SettingsFileError>;`

Re-read the file from disk and push any genuinely new content into
live signals/models.

Returns `Ok(true)` if the in-memory state changed as a result,
`Ok(false)` if nothing needed to change (including the common
self-write-notification case — see the module docs' "self-write
suppression contract"). `Ok(false)` is a hard guarantee that nothing
was touched: no signal fired, no model mutated.
