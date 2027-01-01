# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2027 FernTech

"""The walls of a drawing made with wgpu, read and edited in `floor-plan`.

Each wall in view is an object of the picture, within its house. Enter takes the
one the reader is on out of the drawing and puts it in the scene above, where Alt
with an arrow moves it. Escape puts it back and comes back to it.
"""

from reader_lib.checks import focused, in_tree, said
from reader_lib.scenario import Scenario

VIEW = {"name": "Floor plan"}


def body(run):
    run.wait_for(**VIEW)
    with run.act("the walls are in the tree, within their houses", [
        in_tree(role="list box", name="Street 1, number 1"),
        in_tree(name="Partition"),
        in_tree(name="Door"),
    ], should="each wall is a node a reader finds"):
        pass
    run.grab_focus(**VIEW)
    with run.act("Home: the first wall", [
        focused(name="Bearing wall"), said("Bearing wall"), said("0.70 m by 0.30 m"),
    ], should="Home goes to the first wall, and what it is and its size are heard"):
        run.key("Home")
    with run.act("Right: the window beside it", [
        focused(name="Window"), said("Window"), said("1.50 m by 0.30 m"),
    ], should="Right goes to the next piece of the street side"):
        run.key("Right")
    with run.act("Enter picks the window", [said("Window picked")],
                 should="the reader hears that it is picked, and what to do with it"):
        run.key("Enter")
    with run.act("Alt and Down move it", [said("Moved 1 item")],
                 should="the scene says what it did"):
        run.key("Alt+Down")
    with run.act("Escape puts it back", [focused(name="Window"), said("Window put back")],
                 should="focus is on the window again, in the drawing, and it is heard"):
        run.key("Escape")


SCENARIOS = [
    Scenario("floor-plan-walls", "floor-plan", body,
             "the walls of a drawing under a scene, read, picked and moved"),
]
