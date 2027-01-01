# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2027 FernTech

"""The clips of a picture drawn with wgpu, read and edited in `timeline`.

Each clip in view is an object of the picture. The arrows go from clip to clip
through the whole hour, Alt with an arrow moves the one they are on and says
where it is now, F2 opens a field on it, Escape leaves the field for the clip.
"""

from reader_lib.checks import focused, in_tree, said
from reader_lib.scenario import Scenario

VIEW = {"name": "Timeline"}


def body(run):
    run.wait_for(**VIEW)
    with run.act("the clips are in the tree, within their tracks", [
        in_tree(role="list box", name="Kick"),
        in_tree(name="Kick 1"),
        in_tree(name="Kick 2"),
    ], should="each clip is a node a reader finds"):
        pass
    run.grab_focus(**VIEW)
    for key, name, value, should in [
        ("Home", "Kick 1", "seconds", "Home goes to the first clip"),
        ("Right", "Kick 2", "seconds", "Right goes to the next clip of the track"),
    ]:
        with run.act(f"{key}: {name}", [focused(name=name), said(name), said(value)],
                     should=f"{should}, and where it is and how long are heard"):
            run.key(key)
    with run.act("Alt and Right move the clip", [said("Starts at")],
                 should="the reader hears where the clip starts now"):
        run.key("Alt+Right")
    with run.act("F2 opens the field of the name", [
        focused(name="Clip name"), said("Clip name"), said("Kick 2"),
    ], should="focus is in the field, on the old name"):
        run.key("F2")
    with run.act("Escape comes back to the clip", [focused(name="Kick 2"), said("Kick 2")],
                 should="focus is on the clip that was being renamed"):
        run.key("Escape")


SCENARIOS = [
    Scenario("timeline-clips", "timeline", body,
             "the clips of a picture drawn with wgpu, read, moved and renamed"),
]
