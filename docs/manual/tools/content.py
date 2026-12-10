"""The manual's text, as a list of blocks. See build_docs.py for the block types.

A step is ("step", id, title, tag, [(quantity, catalogue key), ...], picture, text, picture height in cm).
Step ids are a letter and a number (A1, A2, B1 ...): the letter is the sub-assembly, and the tutorial
video turns each letter into a chapter.
"""
# key -> (label, picture name or screw length in mm)
CATALOG = {
    "M3x8": ("M3 x 8", 8),
    "insert": ("M3 insert", "insert"),
    "base": ("base", "part-base"),
}

BLOCKS = [
    ("h", "How this manual works"),
    ("p", "TODO how many small builds, in which order."),
    ("img", "map", 0.74),
    ("p", "In every picture the **coloured** parts are the ones you add in that step. **Pale** parts are already "
          "there. A blue arrow shows the way a part goes on."),
    ("screws",),
    ("h", "Parts"),
    ("parts", [(1, "base")]),
    ("h", "A  TODO first sub-assembly"),
    ("step", "A1", "TODO what happens", "", [(1, "base"), (2, "M3x8")], "a1",
     "TODO one or two sentences: what to do, and how to tell it went right.", 7.5),
]
