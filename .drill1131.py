#!/usr/bin/env python3
"""TASK-1131 transfer asserts' drills on main (calls agent, 2026-12-25): `.drill1131.py <tree> T1|T2|BT1|BT2`.
T1  take_transfer drops the new call's own mute       -> "take_transfer keeps a mute clicked while the new call was placed"
T2  the hand-over drops it                             -> "the hand-over keeps a mute clicked while the new call was placed"
BT1/BT2 the same text left only outside its function   -> the same messages"""
import sys
root, which = sys.argv[1].rstrip("/") + "/", sys.argv[2]
B, C = "desktop/src/backend.rs", "desktop/src/backend_calling.rs"
TT = "transfer_mute(slot.shown_mute(), mute.load(Ordering::SeqCst))"
TH = "let muted = transfer_mute(self.shown_mute(), starting.load(Ordering::SeqCst));"
def sub(path, old, new, append=None):
    p = root + path; s = open(p).read()
    assert s.count(old) == 1, (path, old)
    s = s.replace(old, new)
    if append: s += append
    open(p, "w").write(s)
if which == "T1": sub(C, "let muted = " + TT + ";", "let muted = { let _ = &mute; slot.shown_mute() };")
elif which == "T2": sub(B, TH, "let muted = { let _ = starting; self.shown_mute() };")
elif which == "BT1": sub(C, TT, TT.replace("), mute", ") /* DRILL BT1 */, mute"), append=f"/* DRILL BT1:\n{TT}\n*/\n")
elif which == "BT2": sub(B, TH, TH.replace(" = transfer_mute", " = /* DRILL BT2 */ transfer_mute"), append=f"/* DRILL BT2:\n{TH}\n*/\n")
else: sys.exit("T1, T2, BT1 or BT2")
print("applied", which)
