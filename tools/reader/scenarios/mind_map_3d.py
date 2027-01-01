# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2027 FernTech

"""The nodes of a map drawn in depth with wgpu, read and edited in `mind-map-3d`.

The arrows turn the map until Enter goes into it. Then they move from a node to
the nearest one, F2 renames where the reader is, and Escape gives the camera back.
"""

from reader_lib.checks import focused, in_tree, said
from reader_lib.scenario import Scenario

VIEW = {"name": "Mind map, 3D view"}


def body(run):
    run.wait_for(**VIEW)
    with run.act("the nodes that can be read are in the tree", [
        in_tree(role="list box", name="Nodes"),
        in_tree(name="Water"),
        in_tree(name="Energy"),
    ], should="each node whose name shows is one a reader finds"):
        pass
    with run.act("focus comes to the map", [
        focused(**VIEW), said("Mind map, 3D view"), said("Enter goes into it"),
    ], should="what it is and how to go into it are heard"):
        run.grab_focus(**VIEW)
    with run.act("Enter: the node in the middle", [
        focused(name="A city to live in"), said("A city to live in"),
        said("The middle of the map, 9 nodes under it"),
    ], should="its name and its place in the map are heard"):
        run.key("Enter")
    with run.act("End: the last node that shows", [said("In ")],
                 should="a node and the one it is under are heard"):
        run.key("End")
    with run.act("Home: the first node", [focused(name="A city to live in")],
                 should="the middle of the map is heard"):
        run.key("Home")
    with run.act("F2 renames it", [
        focused(role="entry", name="Node name"), said("Node name"),
    ], should="the field has the focus and is heard"):
        run.key("F2")
    with run.act("a name is typed", should="the letters are heard"):
        run.type("Our city")
    with run.act("Enter keeps the name and comes back to the map", [
        focused(name="Our city"), said("Our city"),
    ], should="the reader is on the node again, and its new name is heard"):
        run.key("Enter")


SCENARIOS = [
    Scenario("mind-map-3d-nodes", "mind-map-3d", body,
             "the nodes of a map in depth, read and renamed"),
]
