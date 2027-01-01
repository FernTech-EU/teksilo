# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2027 FernTech

"""A distance measured with the keyboard in a scan drawn with wgpu, in `point-cloud`.

The arrows turn the scan and M takes the point in the middle of the view. Enter
then goes into the measures, and Escape gives the camera back.
"""

from reader_lib.checks import focused, in_tree, said
from reader_lib.scenario import Scenario

VIEW = {"name": "Scan of a village square, 3D view"}


def body(run):
    run.wait_for(**VIEW)
    with run.act("focus comes to the scan", [
        focused(**VIEW), said("Scan of a village square"), said("M puts an end of a measure"),
    ], should="what it is and how to measure are heard"):
        run.grab_focus(**VIEW)
    with run.act("M puts the first end", [said("First end at E 652")],
                 should="where it is put is heard"):
        run.key("m")
    with run.act("the arrows turn the scan", should="nothing has to be heard"):
        for _ in range(4):
            run.key("Left")
    with run.act("M puts the other end", [
        said("across"), in_tree(name="Measure 1"),
    ], should="the distance is heard"):
        run.key("m")
    with run.act("another measure, from there", [in_tree(name="Measure 2")],
                 should="it is heard as the first one was"):
        run.key("m")
        for _ in range(4):
            run.key("Left")
        run.key("m")
    # Orca read it as it came, selected, and does not say it twice.
    with run.act("Enter goes into the measures", [focused(name="Measure 2")],
                 should="the reader is on the last one"):
        run.key("Enter")
    with run.act("Page Up: the one before", [
        focused(name="Measure 1"), said("Measure 1"), said("across"),
    ], should="its name and its length are heard"):
        run.key("Page_Up")
    with run.act("Delete removes it", [said("Measure 1 removed")],
                 should="that it went is heard"):
        run.key("Delete")


SCENARIOS = [
    Scenario("point-cloud-measure", "point-cloud", body,
             "a distance measured in a scan with the keyboard"),
]
