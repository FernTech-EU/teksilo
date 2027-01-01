# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2027 FernTech

"""The features of a part drawn with wgpu, read and travelled in `cad-view`.

The part is one widget: what is in its picture is listed for a screen reader
with `AccessObjects`. Enter goes from the camera into the part, the arrows and
the page keys travel among the features, Enter or Space selects one, Escape
comes back.
"""

from reader_lib.checks import event, focused, in_tree, said
from reader_lib.scenario import Scenario

VIEW = {"name": "Flange, 3D view"}


def body(run):
    run.wait_for(**VIEW)
    with run.act("the features are in the tree", [
        in_tree(role="list item", name=name) for name in ("Plate", "Boss", "Bore", "Holes")
    ], should="each feature is a node a reader finds"):
        pass
    run.grab_focus(**VIEW)
    steps = [
        ("Return", "Plate", "Length 160.0 mm", "Enter goes into the part"),
        ("Page_Down", "Boss", "Boss height 30.0 mm", "Page Down goes to the next feature"),
        ("Page_Down", "Bore", "Bore diameter 26.0 mm", "and the next"),
        ("End", "Holes", "Hole diameter 12.0 mm", "End goes to the last"),
    ]
    for key, name, value, should in steps:
        state = [] if name == "Plate" else [said("not selected")]
        with run.act(f"{key}: {name}", [focused(name=name), said(name), said(value), *state],
                     should=f"{should}, and its dimensions are heard"):
            run.key(key)
    # Orca speaks a selection that changes under focus for Space alone.
    with run.act("Space selects Holes", [
        event("object:state-changed:selected", role="list item", name_contains="Holes"),
        said("selected"),
    ], should="the reader hears that it is selected"):
        run.key("space")
    with run.act("Escape comes back to the camera", [focused(**VIEW), said("Flange, 3D view")],
                 should="focus is on the view again"):
        run.key("Escape")


SCENARIOS = [
    Scenario("cad-view-features", "cad-view", body,
             "the features of a part drawn with wgpu, read and travelled"),
]
