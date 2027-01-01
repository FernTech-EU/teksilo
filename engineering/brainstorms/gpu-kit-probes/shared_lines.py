#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2027 FernTech
"""Count the lines the four GpuView examples have in common.

A line counts when, once trimmed, it is at least 16 characters long and is not
a comment, a `use`, or an attribute. `mind_map_3d` includes `cad_view`'s camera
by `#[path]`, so that file is counted once, for `cad_view`.

Run from the repository root: python3 engineering/brainstorms/gpu-kit-probes/shared_lines.py
"""
import collections, itertools, pathlib

EXAMPLES = ["cad_view", "mind_map_3d", "timeline", "floor_plan"]

def lines(example, tests):
    out = collections.Counter()
    total = 0
    for path in sorted(pathlib.Path("examples", example, "src").iterdir()):
        is_test = path.name == "tests.rs"
        if is_test != tests:
            continue
        text = path.read_text()
        if not tests and "#[cfg(test)]" in text:
            text = text.split("#[cfg(test)]")[0]
        for line in text.splitlines():
            line = line.strip()
            total += bool(line)
            if len(line) < 16 or line.startswith(("//", "use ", "#[", "#!")):
                continue
            out[line] += 1
    return out, total

for tests in (False, True):
    print("tests.rs" if tests else "sources without their tests")
    sets = {e: lines(e, tests) for e in EXAMPLES}
    for e, (_, total) in sets.items():
        print(f"  {e}: {total} lines that are not blank")
    for a, b in itertools.combinations(EXAMPLES, 2):
        shared = sum((sets[a][0] & sets[b][0]).values())
        print(f"  {a} and {b}: {shared} lines the same")
    everywhere = sets[EXAMPLES[0]][0]
    for e in EXAMPLES[1:]:
        if sets[e][1]:
            everywhere = everywhere & sets[e][0]
    print(f"  in all that have such files: {sum(everywhere.values())}")
