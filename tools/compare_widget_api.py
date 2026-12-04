#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

"""Compare two `extract_widget_api.py --all -f json` extractions.

    python3 tools/compare_widget_api.py BEFORE.json AFTER.json
    python3 tools/compare_widget_api.py --test

Prints every real difference and exits 1 when there is one, 0 otherwise. This
is the public-API invariant of the `teksilo-widgets` split: each step extracts
the API again and compares it with the baseline taken before the step.

What is not a difference:

* where a file is: the `file` field of an entry. A module that moves to a
  `teksilo-widgets-*` crate keeps its entry under another path;
* an entry with no items: the extraction lists every source file, so a
  helper module with only a `//!` header comes and goes as files are split
  or moved, and it carries no API;
* the order of entries.

Everything else is: an entry or item that appears, disappears or changes in
any field (signature, docs, hidden, cfg, variants, fields, defaults,
methods, group, import paths), and an item that moves to another entry
(which moves it to another catalog page).

Entries are matched by module name and the names of their items, then by
module name alone when that is unique on both sides, so a changed item is
reported inside its entry rather than as a removed and an added entry.

A script of its own rather than a mode of the extractor: the extractor is
embedded byte for byte in `cargo-teksilo` and shipped to every application
that installs it, and comparing two extractions is a job of this
repository's maintenance, which reads two JSON files and needs nothing from
the extractor's parser.
"""

from __future__ import annotations

import argparse
import difflib
import json
import sys
from collections import Counter

# Fields of an entry that say where it is, not what it is.
PATH_FIELDS = ("file",)


def _canon(value: object) -> str:
    return json.dumps(value, sort_keys=True, ensure_ascii=False)


def _entries(data: list) -> "tuple[list[dict], int]":
    """The entries that carry API, without their path fields, and how many
    empty ones were dropped."""
    out, empty = [], 0
    for entry in data:
        if not entry.get("items"):
            empty += 1
            continue
        out.append({k: v for k, v in entry.items() if k not in PATH_FIELDS})
    return out, empty


def _item_key(item: dict) -> "tuple[str, str]":
    return item.get("kind", ""), item.get("name", "")


def _names(entry: dict) -> "tuple":
    return tuple(sorted(_item_key(it) for it in entry["items"]))


def _value_diff(label: str, a: object, b: object) -> "list[str]":
    """A field that differs, as one message: both values, or a unified diff
    of them when they are long."""
    sa = json.dumps(a, indent=1, sort_keys=True, ensure_ascii=False)
    sb = json.dumps(b, indent=1, sort_keys=True, ensure_ascii=False)
    if "\n" not in sa and "\n" not in sb and len(sa) + len(sb) < 160:
        return [f"{label}: {sa} -> {sb}"]
    lines = difflib.unified_diff(sa.splitlines(), sb.splitlines(), "before", "after", lineterm="", n=1)
    return ["\n".join([f"{label}:"] + ["    " + ln for ln in lines])]


def _diff_items(where: str, a: "list[dict]", b: "list[dict]") -> "tuple[list[str], list, list]":
    """Differences between two item lists of one entry, plus the items only
    in `a` and only in `b`, for move detection."""
    out: list[str] = []
    by_a: dict = {}
    by_b: dict = {}
    for it in a:
        by_a.setdefault(_item_key(it), []).append(it)
    for it in b:
        by_b.setdefault(_item_key(it), []).append(it)
    gone, new = [], []
    for key in sorted(set(by_a) | set(by_b)):
        xs, ys = by_a.get(key, []), by_b.get(key, [])
        # Identical ones pair off first, whatever their order.
        rest_y = list(ys)
        rest_x = []
        for x in xs:
            hit = next((y for y in rest_y if _canon(y) == _canon(x)), None)
            if hit is None:
                rest_x.append(x)
            else:
                rest_y.remove(hit)
        for x, y in zip(rest_x, rest_y):
            label = f"{where}: {key[0]} {key[1]}"
            for field in sorted(set(x) | set(y)):
                if _canon(x.get(field)) != _canon(y.get(field)):
                    out += _value_diff(f"{label}: {field}", x.get(field), y.get(field))
        gone += [(where, x) for x in rest_x[len(rest_y):]]
        new += [(where, y) for y in rest_y[len(rest_x):]]
    return out, gone, new


def compare(before: list, after: list) -> "list[str]":
    """Every real difference between two extractions, one message each (a
    message may span several lines)."""
    a, a_empty = _entries(before)
    b, b_empty = _entries(after)
    out: list[str] = []
    # Identical entries pair off.
    rest_b = Counter(_canon(e) for e in b)
    left_a = []
    for e in a:
        c = _canon(e)
        if rest_b[c]:
            rest_b[c] -= 1
        else:
            left_a.append(e)
    left_b = []
    for e in b:
        c = _canon(e)
        if rest_b[c]:
            rest_b[c] -= 1
            left_b.append(e)

    pairs = []
    for match in (lambda e: (e["module"], _names(e)), lambda e: e["module"]):
        keys_a = Counter(match(e) for e in left_a)
        keys_b = Counter(match(e) for e in left_b)
        for e in list(left_a):
            k = match(e)
            if keys_a[k] == 1 and keys_b[k] == 1:
                f = next(x for x in left_b if match(x) == k)
                pairs.append((e, f))
                left_a.remove(e)
                left_b.remove(f)

    gone_items, new_items = [], []
    for e, f in pairs:
        where = f"entry {e['module']}"
        for field in sorted((set(e) | set(f)) - {"items"}):
            if _canon(e.get(field)) != _canon(f.get(field)):
                out += _value_diff(f"{where}: {field}", e.get(field), f.get(field))
        msgs, gone, new = _diff_items(where, e["items"], f["items"])
        out += msgs
        gone_items += gone
        new_items += new
    for e in left_a:
        gone_items += [(f"entry {e['module']}", it) for it in e["items"]]
        out.append(f"entry {e['module']}: removed")
    for f in left_b:
        new_items += [(f"entry {f['module']}", it) for it in f["items"]]
        out.append(f"entry {f['module']}: added")

    # An item that left one entry and arrived in another unchanged moved.
    for where, it in gone_items:
        hit = next((n for n in new_items if _canon(n[1]) == _canon(it)), None)
        k = _item_key(it)
        if hit is not None:
            new_items.remove(hit)
            out.append(f"{k[0]} {k[1]}: moved from {where} to {hit[0]}")
        else:
            out.append(f"{where}: {k[0]} {k[1]}: removed")
    for where, it in new_items:
        k = _item_key(it)
        out.append(f"{where}: {k[0]} {k[1]}: added")
    return out


def _self_test() -> int:
    def item(name: str, **kw: object) -> dict:
        base = {"kind": "struct", "name": name, "signature": f"pub struct {name}", "doc": "",
                "hidden": False, "cfg": [], "variants": [], "fields": [], "restricted_fields": False,
                "default": None, "methods": [], "group": None,
                "imports": [{"path": f"teksilo::widgets::{name}"}]}
        base.update(kw)
        return base

    def entry(module: str, file: str, *items: dict, header: str = "") -> dict:
        return {"module": module, "file": file, "cfg": [], "header_doc": header, "items": list(items)}

    before = [
        entry("button", "/a/crates/teksilo-widgets/src/button.rs", item("Button"), header="A button."),
        entry("interaction", "/a/crates/teksilo-widgets/src/common/interaction.rs"),
        entry("state", "/a/crates/teksilo-widgets/src/rich_text/state.rs", item("State"), item("Rect")),
        entry("state", "/a/crates/teksilo-widgets/src/text_input/state.rs", item("Shared")),
        entry("paint", "/a/crates/teksilo-widgets/src/rich_text/paint.rs", item("Painter")),
    ]
    # Every file moved, an empty helper entry appeared, the order changed.
    after = [
        entry("state", "/b/crates/teksilo-widgets-fields/src/text_input/state.rs", item("Shared")),
        entry("paint", "/b/crates/teksilo-widgets-text/src/text_paint/paint.rs", item("Painter")),
        entry("button", "/b/crates/teksilo-widgets-controls/src/button.rs", item("Button"), header="A button."),
        entry("styles", "/b/crates/teksilo-widgets-controls/src/styles.rs", header="Recipes."),
        entry("state", "/b/crates/teksilo-widgets-editors/src/rich_text/state.rs", item("State"), item("Rect")),
    ]
    assert compare(before, after) == [], compare(before, after)

    changed = json.loads(json.dumps(after))
    changed[2]["header_doc"] = "A push button."
    changed[2]["items"][0]["doc"] = "Clicks."
    changed[2]["items"][0]["imports"] = []
    changed[2]["items"].append(item("ButtonVariant", kind="enum"))
    changed[4]["items"] = [item("State")]  # Rect leaves rich_text/state.rs ...
    changed[1]["items"].append(item("Rect"))  # ... for paint.rs
    changed.append(entry("toggle", "/b/x/toggle.rs", item("Toggle")))
    msgs = compare(before, changed)
    text = "\n".join(msgs)
    for want in (
        "entry button: header_doc",
        "entry button: struct Button: doc",
        "entry button: struct Button: imports",
        "entry button: enum ButtonVariant: added",
        "struct Rect: moved from entry state to entry paint",
        "entry toggle: added",
        "entry toggle: struct Toggle: added",
    ):
        assert want in text, (want, text)
    assert len(msgs) == 7, msgs
    removed = compare(before, after[1:])
    assert removed == ["entry state: removed", "entry state: struct Shared: removed"], removed
    print("compare_widget_api.py self-tests passed.")
    return 0


def main(argv: "list[str]") -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("before", nargs="?")
    ap.add_argument("after", nargs="?")
    ap.add_argument("--test", action="store_true", help="run the self-tests and exit")
    args = ap.parse_args(argv)
    if args.test:
        return _self_test()
    if not (args.before and args.after):
        ap.error("give two JSON files, or --test")
    with open(args.before, encoding="utf-8") as f:
        before = json.load(f)
    with open(args.after, encoding="utf-8") as f:
        after = json.load(f)
    diffs = compare(before, after)
    for d in diffs:
        print(d)
    a, a_empty = _entries(before)
    b, b_empty = _entries(after)
    print(
        f"{len(diffs)} difference(s); {len(a)} and {len(b)} entries with items "
        f"(ignored: {a_empty} and {b_empty} without items, and source paths)",
        file=sys.stderr,
    )
    return 1 if diffs else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
