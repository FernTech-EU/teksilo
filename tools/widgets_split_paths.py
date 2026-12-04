#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

"""Where each source file of `teksilo-widgets` goes when it is split into
`teksilo-widgets-*` crates, and the tool that keeps the docs following it.

The map is `tools/widgets_split_paths.tsv`, one line per file:

    <old path> TAB <new path>

both relative to the repository root. The old path is where the file was in
the single crate (`crates/teksilo-widgets/src/button.rs`), the new one where
it lives once its crate is extracted
(`crates/teksilo-widgets-controls/src/button.rs`). A file that stays in the
facade maps to itself. A file that did not exist in the single crate (a
member crate's `lib.rs`, a test-kit module written from inline code) has `-`
as its old path, so every file of the widget crates is accounted for. Lines
starting with `#` are comments.

The map covers each widget crate's `src/` and the two trees beside it that
its sources read: `resources/` (files a module `include_str!`s, which a
published crate must package) and `proptest-regressions/` (the regression
seeds of the property tests in `src/`, which proptest finds beside the
source file's path). The modules the facade rebuilds from its members' parts
(`common`, `primitives`, `styles`, design section 5.3) keep a file at their
old path as well as at their new one.

The new path of every file with an old path follows from `crate_of()` and
`new_path()` below: the module assignment of the design (section 3.3 of
widgets-split-design.md), as corrected by the preparation steps on the
branch. Change a rule there and run `--write`; the `.tsv` is what other
tools and people read.

Modes:

    --check            fail when a file under the widget crates' `src/` is
                       missing from the map or mapped twice, when a line
                       names a file that exists at neither path, or when a
                       line disagrees with the rules. Run it at every
                       extraction step.
    --write            rewrite the map from the rules: every line's old path,
                       plus each file still under the single crate's `src/`
                       that has no line yet. Lines with `-` are kept.
    --rewrite FILE...  rewrite, in the given text files, every mention of the
                       old path of a file that has already moved (its new path
                       exists, its old one does not), and of a directory all of
                       whose files moved, those that kept their path under it
                       to one new directory (a file renamed out of it, like
                       `rich_text/paint.rs`, does not count). Underscores
                       escaped for Markdown (`date\\_edit.rs`) are matched and
                       kept escaped. Mentions it cannot rewrite are listed; it
                       never guesses.
                       `--dry-run` lists without writing.
    --test             self-test on synthetic trees.

Why a TSV in `tools/`: the map is read by this script, by later steps of the
split and by people grepping for where a file went, so it sits beside the
other repository tools and is plain text with one file per line, which diffs
line by line in review and needs no parser (`awk -F'\\t'`). JSON would put
each pair on several lines and need escaping for nothing.
"""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
REPO_ROOT = SCRIPT_DIR.parent
MAP_FILE = SCRIPT_DIR / "widgets_split_paths.tsv"

FACADE = "crates/teksilo-widgets"
OLD_ROOT = FACADE + "/"
OLD_SRC = OLD_ROOT + "src/"
# The trees of a widget crate the map accounts for, beside `src/`.
DATA_DIRS = ("resources/", "proptest-regressions/")
TREES = ("src/",) + DATA_DIRS

# The modules whose file the facade keeps at the old path, rebuilt from the
# member crates' parts (design section 5.3), while the base crate holds its
# own part at the new path. Both paths exist, both are this line's.
REBUILT = {"common.rs", "primitives.rs", "styles.rs"}

# A resource goes with the lowest crate that includes it: by its path under
# `resources/`, the module whose `include_str!` reads it.
RESOURCE_USERS = {
    "icons/severity-": "severity_badge",
    "icons/builtin-": "icon_button",
}

CRATES = (
    "base", "text", "editors", "controls", "fields", "pickers",
    "collections", "containers", "dialogs", "facade", "testkit",
)

# Top-level modules by crate (design section 3.3).
TOP = {
    "base": """accordion animations card focus_scope keystroke_format layout_integration_tests
        menu menu_context menu_item menu_list modal overlay_trigger panel popover_caret
        popover_surface scroll_area scroll_bar severity_badge shadow text_base_direction tooltip
        common primitives styles""",
    "text": "edit_source",
    "editors": "code_editor editor_shortcuts rich_text",
    "controls": """avatar badge banner breadcrumb button checkbox command_link_button drop_target
        drop_zone icon_button link popover_widget progress_bar radio_button radio_group radio_tile
        radio_tile_group segmented_control slider spinner split_button toggle""",
    "fields": "file_picker_field password_field search_field spin_box text_input text_scale_control",
    "pickers": """calendar color_edit color_picker date_edit date_range_edit date_time_edit
        hex_color_input time_edit""",
    "collections": """combo_box data_views drag_preview font_picker grid_view list_item_a11y
        list_source list_view repeater standard_item table_view tree_source tree_table_view
        tree_view""",
    "containers": """docking group_box group_header menu_bar splitter status_bar tab_widget
        title_bar tool_box toolbar""",
    "dialogs": """command_palette dialog input_dialog language_switcher message_box notification
        privacy_settings shortcut_settings snackbar stepper theme_switcher toast""",
    # `preview_catalog.rs` is the facade's: the module list and the tests that
    # look entries up across groups. The entries themselves are one file per
    # crate under `preview_catalog/` (see PREVIEW_GROUP_CRATES).
    "facade": """lib doc_snippets preview_catalog a11y_container_naming a11y_field_errors
        a11y_form_naming a11y_label_invariant a11y_reachability""",
}
TOP_CRATE = {m: c for c, mods in TOP.items() for m in mods.split()}

# Second-level exceptions under `common/` and `primitives/`.
COMMON = {
    "text": """composition document_offsets editor_runtime input_batch input_editor input_journal
        input_trace notices pending_arrivals word_step""",
    "editors": "editor_focus_tests ime_commit_record_tests text_scroll wrapped_caret",
    "collections": """drop_bands list_nav ordered_move row_metrics row_offsets row_reveal tree_a11y
        tree_expand type_ahead viewport""",
    "pickers": "datetime",
    "facade": "caret_blink_cost_tests",
}
COMMON_CRATE = {m: c for c, mods in COMMON.items() for m in mods.split()}
TEXT_PRIMITIVES = {"text_input_field", "validation_strip"}

# A recipe style goes with the widget it styles; the widget's module is the
# recipe's name unless listed here.
RECIPE_WIDGET = {
    "radio": "radio_button",
    "list_container": "list_view",
    "tab": "tab_widget",
    "table": "table_view",
    "rich_text_editor": "rich_text",
    "popover": "popover_surface",
    # The dialog recipe styles ModalContainer, which is in the base.
    "dialog": "modal",
    "text_input": "edit_source",
    "text_selection": "edit_source",
}

# The test helpers step 0c moved out of the crate, by their old path.
TESTKIT_MOVED = {
    "a11y_set_semantics.rs": "a11y_set_semantics.rs",
    "common/double_click_test.rs": "double_click_test.rs",
    "common/enabled_test.rs": "enabled_test.rs",
    "common/heard_test.rs": "heard_test.rs",
    "common/ime_ops_test.rs": "ime_ops_test.rs",
    "common/locale_switch_test.rs": "locale_switch_test.rs",
    "common/thumb_drag_test.rs": "thumb_drag_test.rs",
}

# `preview_catalog/<crate>.rs` holds the `WidgetCatalog` impls of the types that
# crate owns (design sections 3.4 and 4.4: the trait is foreign, so an impl sits
# with its type). In the crate it becomes that crate's own `preview_catalog.rs`;
# the base's `preview_catalog/base/icons.rs` becomes `preview_catalog/icons.rs`
# beside it.
PREVIEW_GROUP_CRATES = (
    "base", "collections", "containers", "controls", "dialogs", "fields", "pickers",
)

# Files whose path inside their crate changes. The rich text paint pass and
# its image cache are shared with the field engine, so they leave `rich_text`
# for the text crate's `text_paint` module (design section 3.3), keeping
# their names so `super::image_cache` still resolves.
RENAMED = {
    "rich_text/paint.rs": "text_paint/paint.rs",
    "rich_text/image_cache.rs": "text_paint/image_cache.rs",
}


def crate_of(rel: str) -> str:
    """The crate a file of the single crate goes to, by its path under `src/`."""
    if rel in TESTKIT_MOVED:
        return "testkit"
    if rel in RENAMED:
        return "text"
    parts = rel[: -len(".rs")].split("/")
    top = parts[0]
    if top == "primitives" and len(parts) > 1 and parts[1] in TEXT_PRIMITIVES:
        return "text"
    if top == "common" and len(parts) > 1 and parts[1] in COMMON_CRATE:
        return COMMON_CRATE[parts[1]]
    if top == "styles" and len(parts) > 1:
        name = parts[1].removeprefix("recipe_").removesuffix("_style")
        return crate_of(RECIPE_WIDGET.get(name, name) + ".rs")
    if top == "preview_catalog" and len(parts) > 1:
        if parts[1] in PREVIEW_GROUP_CRATES:
            return parts[1]
        raise KeyError(f"{rel}: not a file of a preview_catalog group (add it to PREVIEW_GROUP_CRATES)")
    if top not in TOP_CRATE:
        raise KeyError(f"no crate for {rel}: add its module to TOP in {Path(__file__).name}")
    return TOP_CRATE[top]


def crate_dir(crate: str) -> str:
    return FACADE if crate == "facade" else f"{FACADE}-{crate}"


def new_path(old: str) -> str:
    """The new path of a file by its old one (both repository-relative)."""
    if old.startswith(OLD_ROOT + "resources/"):
        rel = old[len(OLD_ROOT + "resources/"):]
        users = [m for prefix, m in RESOURCE_USERS.items() if rel.startswith(prefix)]
        if not users:
            raise KeyError(f"{old}: no module includes it (add it to RESOURCE_USERS)")
        return f"{crate_dir(crate_of(users[0] + '.rs'))}/resources/{rel}"
    if old.startswith(OLD_ROOT + "proptest-regressions/"):
        rel = old[len(OLD_ROOT + "proptest-regressions/"):]
        if not rel.endswith(".txt"):
            raise KeyError(f"{old}: not a proptest regression file")
        source = new_path(OLD_SRC + rel[: -len(".txt")] + ".rs")
        krate, _, src_rel = source.partition("/src/")
        return f"{krate}/proptest-regressions/{src_rel[: -len('.rs')]}.txt"
    rel = old[len(OLD_SRC):]
    crate = crate_of(rel)
    if crate == "testkit":
        rel = TESTKIT_MOVED[rel]
    parts = rel[: -len(".rs")].split("/")
    if parts[0] == "preview_catalog" and len(parts) > 1:
        rel = "preview_catalog.rs" if len(parts) == 2 else "/".join(["preview_catalog"] + parts[2:]) + ".rs"
    rel = RENAMED.get(rel, rel)
    return f"{crate_dir(crate)}/src/{rel}"


@dataclass
class Row:
    old: str  # "-" for a file new in the split
    new: str
    line: int


def read_map(path: Path) -> "list[Row]":
    rows = []
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        cells = line.split("\t")
        if len(cells) != 2 or not all(cells):
            raise SystemExit(f"{path}:{n}: expected <old>TAB<new>, got {line!r}")
        rows.append(Row(cells[0], cells[1], n))
    return rows


HEADER = """\
# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech
#
# Old path (in the single teksilo-widgets crate) TAB new path (in its
# teksilo-widgets-* crate), for every file of the widget crates' src/,
# resources/ and proptest-regressions/; `-` for a file new in the split.
# Generated and checked by tools/widgets_split_paths.py, which documents the
# format and the rules.
"""


def widget_crate_dirs(root: Path) -> "list[Path]":
    """Every widget crate the map can send a file to, that exists."""
    return [root / crate_dir(c) for c in CRATES if (root / crate_dir(c) / "src").is_dir()]


def source_files(root: Path) -> "list[str]":
    """Every file under the widget crates' `src/` and data trees, repository-relative."""
    out = []
    for d in widget_crate_dirs(root):
        for tree in TREES:
            if (d / tree).is_dir():
                out += [p.relative_to(root).as_posix() for p in (d / tree).rglob("*") if p.is_file()]
    return sorted(out)


def check(root: Path, map_path: Path) -> "list[str]":
    """Every problem with the map against the tree at `root`."""
    rows = read_map(map_path)
    errors = []
    claims: dict[str, list[Row]] = {}
    seen_old: dict[str, Row] = {}
    for r in rows:
        if r.old != "-":
            if r.old in seen_old:
                errors.append(f"line {r.line}: {r.old} is mapped twice (also line {seen_old[r.old].line})")
            seen_old[r.old] = r
            if not any(r.old.startswith(OLD_ROOT + t) for t in TREES):
                errors.append(f"line {r.line}: old path {r.old} is not under {OLD_ROOT}{{{','.join(TREES)}}}")
            else:
                try:
                    want = new_path(r.old)
                except KeyError as e:
                    errors.append(f"line {r.line}: {e.args[0]}")
                    want = r.new
                if want != r.new:
                    errors.append(f"line {r.line}: {r.old} maps to {r.new}, the rules say {want} (run --write)")
        claims.setdefault(r.new, []).append(r)
        if r.old != "-" and r.old != r.new:
            claims.setdefault(r.old, []).append(r)
        here = [p for p in (r.old, r.new) if p != "-" and (root / p).is_file()]
        if not here and r.old != "-":
            errors.append(f"line {r.line}: neither {r.old} nor {r.new} exists")
        if len(here) == 2 and r.old != r.new and r.old.removeprefix(OLD_SRC) not in REBUILT:
            errors.append(f"line {r.line}: both {r.old} and {r.new} exist")
    for f in source_files(root):
        mine = claims.get(f, [])
        if not mine:
            errors.append(f"{f} is not in the map")
        elif len(mine) > 1:
            errors.append(f"{f} is mapped twice (lines {', '.join(str(r.line) for r in mine)})")
    return errors


def write(root: Path, map_path: Path) -> int:
    rows = read_map(map_path) if map_path.exists() else []
    olds = {r.old for r in rows if r.old != "-"}
    olds |= {f for f in source_files(root) if f.startswith(OLD_ROOT)}
    lines = [(old, new_path(old)) for old in sorted(olds)]
    lines += sorted((r.old, r.new) for r in rows if r.old == "-")
    map_path.write_text(HEADER + "".join(f"{a}\t{b}\n" for a, b in lines), encoding="utf-8")
    print(f"wrote {len(lines)} lines to {map_path}", file=sys.stderr)
    return 0


# `teksilo-widgets/` then one of the trees the map covers and a file or
# directory path in it. The lookbehind keeps `teksilo-widgets-base/src/` and
# longer names out. Markdown that escapes its underscores (`date\_edit.rs`)
# is matched too: the path is looked up unescaped and written back escaped.
MENTION_RE = re.compile(
    r"(?<![\w-])teksilo-widgets/((?:src|resources|proptest-regressions)/(?:[A-Za-z0-9_/-]|\\_)*(?:\.(?:rs|svg|txt)\b)?)"
)
FILE_SUFFIXES = (".rs", ".svg", ".txt")


def rewrite_text(text: str, moves: "dict[str, str]", olds: "set[str]") -> "tuple[str, list[str]]":
    """`text` with the mentions of moved files and directories rewritten, and
    the mentions left alone that name a moved or partly moved path.

    `moves` maps the old crate-relative path of each moved file
    (`src/button.rs`) to its new repository-relative path; `olds` holds every
    old crate-relative path in the map."""
    unresolved: list[str] = []

    def repl(m: "re.Match[str]") -> str:
        raw = m.group(1)
        escaped = "\\_" in raw
        rel = raw.replace("\\_", "_")

        def out(path: str) -> str:
            return path.replace("_", "\\_") if escaped else path

        if rel.endswith(FILE_SUFFIXES):
            if rel in moves:
                return out(moves[rel].removeprefix("crates/"))
            if rel not in olds:
                unresolved.append(f"{rel}: not in the map")
            return m.group(0)
        prefix = rel if rel.endswith("/") else rel + "/"
        under = [o for o in olds if o.startswith(prefix)]
        moved = [o for o in under if o in moves]
        if not under:
            # A name cut short (`styles/recipe_*_style.rs` stops at the `*`)
            # or a directory the map never had.
            unresolved.append(f"{rel}: not a file or directory of the map")
            return m.group(0)
        if not moved or len(moved) != len(under):
            if moved:
                unresolved.append(f"{rel}: a directory whose files have not all moved")
            return m.group(0)
        # The directory goes where the files that kept their path under it
        # went. Files renamed out of it (RENAMED) are no longer under any
        # directory of that name, so they do not make it ambiguous; a
        # directory whose files kept their path in two crates (`primitives/`,
        # `common/`) is left alone.
        kept = [o for o in moved if moves[o].endswith("/" + o)]
        dirs = {moves[o][: len(moves[o]) - len(o)] for o in kept}
        if len(dirs) == 1:
            return out(dirs.pop().removeprefix("crates/") + rel)
        unresolved.append(f"{rel}: a directory whose files are in several crates")
        return m.group(0)

    return MENTION_RE.sub(repl, text), unresolved


def rewrite(root: Path, map_path: Path, files: "list[str]", dry_run: bool) -> int:
    rows = read_map(map_path)
    olds = {r.old[len(OLD_ROOT):] for r in rows if r.old != "-"}
    moves = {
        r.old[len(OLD_ROOT):]: r.new
        for r in rows
        if r.old != "-" and r.old != r.new
        and (root / r.new).is_file() and not (root / r.old).is_file()
    }
    changed = 0
    for name in files:
        p = Path(name)
        text = p.read_text(encoding="utf-8")
        new, unresolved = rewrite_text(text, moves, olds)
        for u in unresolved:
            print(f"{name}: left as is: {u}")
        if new != text:
            changed += 1
            if not dry_run:
                p.write_text(new, encoding="utf-8")
    verb = "would rewrite" if dry_run else "rewrote"
    print(f"{verb} {changed} of {len(files)} files", file=sys.stderr)
    return 0


def _self_test() -> int:
    import tempfile

    assert crate_of("button.rs") == "controls"
    assert crate_of("button/tooltip_tests.rs") == "controls"
    assert crate_of("primitives/hstack.rs") == "base"
    assert crate_of("primitives/text_input_field/state.rs") == "text"
    assert crate_of("common/datetime/parse.rs") == "pickers"
    assert crate_of("common/interaction.rs") == "base"
    assert crate_of("styles/recipe_radio_style.rs") == "controls"
    assert crate_of("styles/recipe_dialog_style.rs") == "base"
    assert crate_of("styles/recipe_text_input_style.rs") == "text"
    assert crate_of("preview_catalog/base/icons.rs") == "base"
    assert crate_of("preview_catalog/controls.rs") == "controls"
    assert crate_of("preview_catalog.rs") == "facade"
    assert new_path(OLD_SRC + "preview_catalog.rs") == OLD_SRC + "preview_catalog.rs"
    assert new_path(OLD_SRC + "preview_catalog/base/icons.rs") == FACADE + "-base/src/preview_catalog/icons.rs"
    assert new_path(OLD_SRC + "preview_catalog/pickers.rs") == FACADE + "-pickers/src/preview_catalog.rs"
    assert new_path(OLD_SRC + "rich_text/paint.rs") == FACADE + "-text/src/text_paint/paint.rs"
    assert new_path(OLD_SRC + "lib.rs") == OLD_SRC + "lib.rs"
    assert new_path(OLD_SRC + "common/heard_test.rs") == FACADE + "-testkit/src/heard_test.rs"
    assert new_path(OLD_ROOT + "resources/icons/severity-info.svg") == FACADE + "-base/resources/icons/severity-info.svg"
    assert new_path(OLD_ROOT + "resources/icons/builtin-add.svg") == FACADE + "-controls/resources/icons/builtin-add.svg"
    assert new_path(OLD_ROOT + "proptest-regressions/splitter/distribute.txt") == (
        FACADE + "-containers/proptest-regressions/splitter/distribute.txt"
    )
    assert new_path(OLD_ROOT + "proptest-regressions/rich_text/paint.txt") == (
        FACADE + "-text/proptest-regressions/text_paint/paint.txt"
    )
    for bad in ("resources/fonts/x.ttf", "proptest-regressions/button.rs"):
        try:
            new_path(OLD_ROOT + bad)
        except KeyError:
            pass
        else:
            raise AssertionError(f"{bad} must not get a new path")
    try:
        crate_of("nowhere.rs")
    except KeyError:
        pass
    else:
        raise AssertionError("an unknown module must not get a crate")

    with tempfile.TemporaryDirectory() as td:
        root = Path(td)

        def touch(rel: str) -> None:
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text("// x\n", encoding="utf-8")

        for rel in ("lib.rs", "button.rs", "primitives/hstack.rs", "primitives/vstack.rs",
                    "primitives/text_input_field.rs", "styles.rs"):
            touch(OLD_SRC + rel)
        touch(OLD_ROOT + "resources/icons/severity-info.svg")
        touch(OLD_ROOT + "proptest-regressions/primitives/hstack.txt")
        touch(FACADE + "-testkit/src/heard_test.rs")
        touch(FACADE + "-testkit/src/lib.rs")
        touch(FACADE + "-previewer/src/main.rs")  # not a widget crate: never read
        m = root / "map.tsv"
        m.write_text("-\t" + FACADE + "-testkit/src/lib.rs\n", encoding="utf-8")
        assert m.read_text().count("\n") == 1
        # One old path that left in an earlier step.
        m.write_text(m.read_text() + OLD_SRC + "common/heard_test.rs\t" + FACADE + "-testkit/src/heard_test.rs\n")
        write(root, m)
        assert check(root, m) == [], check(root, m)

        text = m.read_text()
        # A file missing from the map.
        m.write_text(text.replace(OLD_SRC + "button.rs\t" + FACADE + "-controls/src/button.rs\n", ""))
        assert any("button.rs is not in the map" in e for e in check(root, m)), check(root, m)
        # A file mapped twice.
        m.write_text(text + "-\t" + OLD_SRC + "lib.rs\n")
        assert any("lib.rs is mapped twice" in e for e in check(root, m)), check(root, m)
        m.write_text(text + OLD_SRC + "button.rs\t" + FACADE + "-controls/src/button.rs\n")
        assert any("button.rs is mapped twice" in e for e in check(root, m)), check(root, m)
        # A line against the rules, and one naming nothing on disk.
        m.write_text(text.replace(FACADE + "-controls/src/button.rs", FACADE + "-base/src/button.rs"))
        assert any("the rules say" in e for e in check(root, m)), check(root, m)
        m.write_text(text + OLD_SRC + "gone.rs\t" + OLD_SRC + "gone.rs\n")
        assert any("neither" in e for e in check(root, m)), check(root, m)
        m.write_text(text)

        # A file moves: the check follows it, and a stale copy is caught.
        (root / (FACADE + "-base/src/primitives")).mkdir(parents=True)
        for rel in ("primitives/hstack.rs", "primitives/vstack.rs"):
            (root / (OLD_SRC + rel)).rename(root / (FACADE + "-base/src/" + rel))
        (root / (OLD_SRC + "button.rs")).rename(root / FACADE / "src" / "stray.rs")
        errors = check(root, m)
        assert any("stray.rs is not in the map" in e for e in errors), errors
        assert any("neither" in e and "button.rs" in e for e in errors), errors
        (root / FACADE / "src" / "stray.rs").rename(root / (OLD_SRC + "button.rs"))
        assert check(root, m) == [], check(root, m)
        touch(OLD_SRC + "primitives/hstack.rs")
        assert any("both" in e for e in check(root, m)), check(root, m)
        (root / (OLD_SRC + "primitives/hstack.rs")).unlink()

        # Rewriting: moved files and wholly moved directories only.
        doc = root / "doc.md"
        doc.write_text(
            "[h](../crates/teksilo-widgets/src/primitives/hstack.rs#L3) and "
            "`crates/teksilo-widgets/src/button.rs` (not moved), "
            "crates/teksilo-widgets/src/primitives/ (split over two crates), "
            "crates/teksilo-widgets/src/lib.rs, "
            "crates/teksilo-widgets-base/src/primitives/vstack.rs, "
            "crates/teksilo-widgets/src/old_gone.rs\n",
            encoding="utf-8",
        )
        rows = read_map(m)
        olds = {r.old[len(OLD_ROOT):] for r in rows if r.old != "-"}
        moves = {
            r.old[len(OLD_ROOT):]: r.new for r in rows
            if r.old != r.new and r.old != "-" and (root / r.new).is_file() and not (root / r.old).is_file()
        }
        out, unresolved = rewrite_text(doc.read_text(), moves, olds)
        assert "../crates/teksilo-widgets-base/src/primitives/hstack.rs#L3" in out, out
        assert "`crates/teksilo-widgets/src/button.rs`" in out, out
        assert "crates/teksilo-widgets/src/primitives/ (split" in out, out
        assert "crates/teksilo-widgets-base/src/primitives/vstack.rs," in out, out
        assert any("primitives/" in u for u in unresolved), unresolved
        assert any("old_gone.rs" in u for u in unresolved), unresolved
        # Once the text field engine leaves too, the directory is still split.
        (root / (FACADE + "-text/src/primitives")).mkdir(parents=True)
        (root / (OLD_SRC + "primitives/text_input_field.rs")).rename(
            root / (FACADE + "-text/src/primitives/text_input_field.rs")
        )
        moves[("src/primitives/text_input_field.rs")] = FACADE + "-text/src/primitives/text_input_field.rs"
        out, unresolved = rewrite_text("crates/teksilo-widgets/src/primitives/ x", moves, olds)
        assert out.startswith("crates/teksilo-widgets/src/primitives/"), out
        # A directory that moved whole is rewritten.
        only_base = {k: v for k, v in moves.items() if "text_input_field" not in k}
        out, _ = rewrite_text(
            "see crates/teksilo-widgets/src/primitives/.", only_base,
            {o for o in olds if o.startswith("src/primitives/") and "text_input" not in o},
        )
        assert out == "see crates/teksilo-widgets-base/src/primitives/.", out

        # The data trees follow their rules, and a rebuilt hub module may be at
        # both paths: the facade's own file at the old one, the base's part at
        # the new one.
        (root / (FACADE + "-text/src/primitives/text_input_field.rs")).rename(
            root / (OLD_SRC + "primitives/text_input_field.rs")
        )
        for rel in ("resources/icons/severity-info.svg", "proptest-regressions/primitives/hstack.txt"):
            (root / (FACADE + "-base/" + rel)).parent.mkdir(parents=True, exist_ok=True)
            (root / (OLD_ROOT + rel)).rename(root / (FACADE + "-base/" + rel))
        touch(FACADE + "-base/src/styles.rs")
        assert check(root, m) == [], check(root, m)
        touch(FACADE + "-base/src/primitives.rs")
        assert any("primitives.rs is not in the map" in e for e in check(root, m)), check(root, m)
        (root / (FACADE + "-base/src/primitives.rs")).unlink()
        touch(OLD_ROOT + "resources/icons/severity-info.svg")
        assert any("both" in e and "severity-info.svg" in e for e in check(root, m)), check(root, m)
        (root / (OLD_ROOT + "resources/icons/severity-info.svg")).unlink()
        touch(OLD_ROOT + "resources/icons/unknown.svg")
        assert any("unknown.svg is not in the map" in e for e in check(root, m)), check(root, m)
        (root / (OLD_ROOT + "resources/icons/unknown.svg")).unlink()
        rows = read_map(m)
        moves = {
            r.old[len(OLD_ROOT):]: r.new for r in rows
            if r.old != r.new and r.old != "-" and (root / r.new).is_file() and not (root / r.old).is_file()
        }
        olds = {r.old[len(OLD_ROOT):] for r in rows if r.old != "-"}
        out, unresolved = rewrite_text(
            "crates/teksilo-widgets/resources/icons/severity-info.svg, "
            "crates/teksilo-widgets/proptest-regressions/primitives/hstack.txt, "
            "crates/teksilo-widgets/src/styles.rs", moves, olds,
        )
        assert out == (
            "crates/teksilo-widgets-base/resources/icons/severity-info.svg, "
            "crates/teksilo-widgets-base/proptest-regressions/primitives/hstack.txt, "
            "crates/teksilo-widgets/src/styles.rs"
        ), out
        assert unresolved == [], unresolved

        # Markdown-escaped underscores: looked up unescaped, written escaped.
        esc = {"src/date_edit.rs": FACADE + "-pickers/src/date_edit.rs",
               "src/rich_text/state.rs": FACADE + "-editors/src/rich_text/state.rs",
               "src/rich_text/paint.rs": FACADE + "-text/src/text_paint/paint.rs",
               "src/primitives/hstack.rs": FACADE + "-base/src/primitives/hstack.rs",
               "src/primitives/text_input_field.rs": FACADE + "-text/src/primitives/text_input_field.rs"}
        out, unresolved = rewrite_text(
            "crates/teksilo-widgets/src/date\\_edit.rs:868, crates/teksilo-widgets/src/date_edit.rs",
            esc, set(esc),
        )
        assert out == (
            "crates/teksilo-widgets-pickers/src/date\\_edit.rs:868, "
            "crates/teksilo-widgets-pickers/src/date_edit.rs"
        ), out
        assert unresolved == [], unresolved
        # A directory one of whose files was renamed into another crate goes
        # where the files that kept their path went, escaped or not.
        out, unresolved = rewrite_text(
            "crates/teksilo-widgets/src/rich\\_text/ and crates/teksilo-widgets/src/rich_text/", esc, set(esc)
        )
        assert out == (
            "crates/teksilo-widgets-editors/src/rich\\_text/ and crates/teksilo-widgets-editors/src/rich_text/"
        ), out
        # A name cut short by a glob is listed, never rewritten.
        out, unresolved = rewrite_text("crates/teksilo-widgets/src/primitives/h*.rs", esc, set(esc))
        assert out == "crates/teksilo-widgets/src/primitives/h*.rs", out
        assert any("not a file or directory" in u for u in unresolved), unresolved
        # A directory whose files kept their path in two crates stays as it is.
        out, unresolved = rewrite_text("crates/teksilo-widgets/src/primitives/", esc, set(esc))
        assert out == "crates/teksilo-widgets/src/primitives/", out
        assert any("several crates" in u for u in unresolved), unresolved
    print("widgets_split_paths.py self-tests passed.")
    return 0


def main(argv: "list[str]") -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    mode = ap.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--write", action="store_true")
    mode.add_argument("--rewrite", nargs="+", metavar="FILE")
    mode.add_argument("--test", action="store_true")
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args(argv)
    if args.test:
        return _self_test()
    if args.write:
        return write(REPO_ROOT, MAP_FILE)
    if args.rewrite:
        return rewrite(REPO_ROOT, MAP_FILE, args.rewrite, args.dry_run)
    errors = check(REPO_ROOT, MAP_FILE)
    for e in errors:
        print(f"{MAP_FILE.name}: {e}", file=sys.stderr)
    if errors:
        return 1
    rows = read_map(MAP_FILE)
    print(f"{MAP_FILE.name}: {len(rows)} files, all accounted for", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
