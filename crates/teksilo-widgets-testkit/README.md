<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# teksilo-widgets-testkit

Test support for the Teksilo widget crates (`teksilo-widgets` and the
`teksilo-widgets-*` crates behind it): the helpers their unit tests share, such
as an assistive-technology listener that records what a screen reader is told,
touch, double-click and thumb-drag drivers, and `FocusSink`, a focusable
stand-in leaf.

It is published only so that those crates, as packaged on crates.io, keep their
tests: they name it in `[dev-dependencies]`, and `cargo test` on a downloaded
crate needs it.

**It is not an API for applications, and it makes no stability promise.** Any
release may change or remove anything in it, whatever the version number says.
Its version follows the rest of the workspace only because every Teksilo crate
is released together. To test an application, use the headless test API of
`teksilo-core` (`WidgetTree` and its `test_api`), which is public API.

Licensed under the Mozilla Public License 2.0.
