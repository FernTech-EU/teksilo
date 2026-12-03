#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

"""List the items a crate's built rustdoc documents more than once.

    python3 tools/find_duplicate_doc_pages.py [--doc-dir target/doc] [CRATE]
    python3 tools/find_duplicate_doc_pages.py --test

Reads the HTML rustdoc wrote for CRATE (default `teksilo_widgets`, the
directory name under `target/doc`, so with underscores) and prints every item
that has a page at two module paths or more: the same kind and name, whose
"Source" link points at the same line of the same file. That is one
definition reachable at several paths, each of which rustdoc inlined.

Why it matters for the `teksilo-widgets` split: the facade re-exports the
modules of its member crates with `#[doc(inline)]`, and rustdoc inlines an
item of another crate wherever it is re-exported, so a member's own
`pub use submodule::X` inside such a module gives `X` a second page
(`animations/struct.Fade.html` and `animations/fade/struct.Fade.html`), where
the single crate listed it as a re-export. `#[doc(no_inline)]` on that
`pub use` puts it back. Run this after `cargo doc -p teksilo-widgets
--no-deps` and compare the list before and after a step.

A page is an item page when its file name is `<kind>.<Name>.html` (struct,
enum, fn, trait, ...); redirect pages rustdoc leaves for moved paths are
skipped. Prints one block per item, then a count by the crate the source is
in. Exits 0 either way: an item a crate re-exports on purpose at two public
paths is a duplicate too, so the list is for reading, not a gate.
"""

from __future__ import annotations

import argparse
import os
import re
import sys
import tempfile
from collections import defaultdict
from pathlib import Path

KINDS = (
    "struct", "enum", "fn", "trait", "type", "constant", "static", "macro",
    "union", "derive", "attr", "traitalias", "primitive",
)
PAGE = re.compile(r"^(" + "|".join(KINDS) + r")\.([A-Za-z0-9_]+)\.html$")
# The item's own source link is the first `<a class="src" ...>` of the page;
# the links of its methods carry `src rightside`.
SRC = re.compile(r'<a class="src" href="([^"#]+)#(\d+)')
REDIRECT = re.compile(r'<meta http-equiv="refresh"')


def duplicates(doc_dir: Path, crate: str) -> "dict[tuple[str, str, str], list[str]]":
    """(kind, name, source file#line) -> the item's page paths, relative to
    the crate's directory, for every item with more than one page."""
    root = doc_dir / crate
    if not root.is_dir():
        raise SystemExit(f"{root} does not exist: build the crate's docs first")
    seen: "dict[tuple[str, str, str], list[str]]" = defaultdict(list)
    for dirpath, _dirs, files in os.walk(root):
        for fn in files:
            m = PAGE.match(fn)
            if not m:
                continue
            path = Path(dirpath) / fn
            html = path.read_text(encoding="utf-8", errors="replace")
            if REDIRECT.search(html):
                continue
            s = SRC.search(html)
            if not s:
                continue
            src = os.path.normpath(os.path.join(dirpath, s.group(1)))
            src = os.path.relpath(src, doc_dir) + "#" + s.group(2)
            seen[(m.group(1), m.group(2), src)].append(str(path.relative_to(root)))
    return {k: sorted(v) for k, v in seen.items() if len(v) > 1}


def source_crate(src: str) -> str:
    # `src/<crate>/<file>.html#line`
    parts = src.split("/")
    return parts[1] if len(parts) > 2 and parts[0] == "src" else "?"


def report(dups: "dict[tuple[str, str, str], list[str]]") -> str:
    out = []
    by_crate: "dict[str, int]" = defaultdict(int)
    for (kind, name, src), pages in sorted(dups.items(), key=lambda kv: (kv[1], kv[0])):
        out.append(f"{kind} {name}  ({src})")
        out.extend(f"    {p}" for p in pages)
        by_crate[source_crate(src)] += 1
    out.append(f"{len(dups)} items with more than one page")
    for c, n in sorted(by_crate.items()):
        out.append(f"  {n} defined in {c}")
    return "\n".join(out)


def _self_test() -> int:
    def page(path: Path, src: str, line: int, redirect: bool = False) -> None:
        path.parent.mkdir(parents=True, exist_ok=True)
        body = '<meta http-equiv="refresh" content="0;URL=x.html">' if redirect else ""
        body += f'<a class="src" href="{src}#{line}">Source</a>'
        body += f'<a class="src rightside" href="{src}#{line + 9}">Source</a>'
        path.write_text(body, encoding="utf-8")

    with tempfile.TemporaryDirectory() as tmp:
        doc = Path(tmp)
        c = doc / "facade"
        # One definition at two paths: a duplicate.
        page(c / "anim" / "struct.Fade.html", "../../src/member/anim/fade.rs.html", 49)
        page(c / "anim" / "fade" / "struct.Fade.html", "../../../src/member/anim/fade.rs.html", 49)
        # Same name, other definitions: not duplicates.
        page(c / "a" / "enum.Mode.html", "../../src/member/a.rs.html", 3)
        page(c / "b" / "enum.Mode.html", "../../src/member/b.rs.html", 3)
        # Same file and line, other kind: not a duplicate.
        page(c / "a" / "fn.Mode.html", "../../src/member/a.rs.html", 3)
        # A redirect page next to the real one is skipped.
        page(c / "struct.Gone.html", "../src/member/gone.rs.html", 1)
        page(c / "old" / "struct.Gone.html", "../../src/member/gone.rs.html", 1, redirect=True)
        # Not an item page.
        page(c / "anim" / "index.html", "../../src/member/anim.rs.html", 1)
        dups = duplicates(doc, "facade")
        expected = {
            ("struct", "Fade", "src/member/anim/fade.rs.html#49"):
                ["anim/fade/struct.Fade.html", "anim/struct.Fade.html"],
        }
        assert dups == expected, dups
        text = report(dups)
        assert "1 items with more than one page" in text, text
        assert "1 defined in member" in text, text
        assert duplicates(doc, "facade") == expected
        try:
            duplicates(doc, "missing")
        except SystemExit:
            pass
        else:
            raise AssertionError("a missing crate directory must fail")
    print("find_duplicate_doc_pages: self-test passed")
    return 0


def main(argv: "list[str]") -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("crate", nargs="?", default="teksilo_widgets")
    ap.add_argument("--doc-dir", default="target/doc")
    ap.add_argument("--test", action="store_true", help="run the self-test and exit")
    args = ap.parse_args(argv)
    if args.test:
        return _self_test()
    print(report(duplicates(Path(args.doc_dir), args.crate)))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
