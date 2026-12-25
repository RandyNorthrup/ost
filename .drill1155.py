#!/usr/bin/env python3
"""TASK-1155 drills on main (calls agent, 2026-12-25): `.drill1155.py <tree> K1..K5|BDK`.
K1 key ignored (pending_is: any pending)            -> "the next meeting"
K2 key not set (asked_on stores an empty key)       -> "the call asked on"
K3 the spawn without the key                        -> "the meeting's unmute acts only on the call it was read on"
K4 the call's end keeps it                          -> "the call's end drops it"
K5 accepting a waiting call keeps it                -> "accepting a waiting call drops it"
BDK the spawn's key check only outside own_server_mute -> as K3"""
import sys
root, which = sys.argv[1].rstrip("/") + "/", sys.argv[2]
B, C, W = "desktop/src/backend.rs", "desktop/src/backend_calling.rs", "desktop/src/call_waiting.rs"
def sub(path, old, new, append=None):
    p = root + path; s = open(p).read()
    assert s.count(old) == 1, (path, old)
    s = s.replace(old, new)
    if append: s += append
    open(p, "w").write(s)
CHECK = "                    if pending_key(call.call_tag(), call.call_id()) != key {\n"
if which == "K1": sub(B, "    pending == Some(key)\n", "    let _ = key;\n    pending.is_some()\n")
elif which == "K2": sub(B, "    call.map(|(tag, id)| pending_key(tag, id))\n", "    call.map(|_| String::new())\n")
elif which == "K3": sub(C, CHECK + "                        return Box::pin(std::future::ready(Ok(())));\n                    }\n", "                    let _ = &key;\n")
elif which == "K4": sub(C, "        // An unmute still asked of the call that ended is over with it.\n        self.as_mut().rust_mut().unmute_pending = None;\n", "")
elif which == "K5": sub(W, "        self.as_mut().rust_mut().unmute_pending = None;\n        let ui = shown_ui(self.rust());\n", "        let ui = shown_ui(self.rust());\n")
elif which == "BDK": sub(C, CHECK, CHECK.replace(" != key {", " != /* DRILL BDK */ key {"),
        append="/* DRILL BDK:\nif pending_key(call.call_tag(), call.call_id()) != key\n*/\n")
else: sys.exit("K1..K5 or BDK")
print("applied", which)
