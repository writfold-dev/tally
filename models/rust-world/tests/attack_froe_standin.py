#!/usr/bin/env python3
"""NOT froe. A stand-in, used only because the suite stops at once when there is no froe program.

It lets the rest of the suite be counted on a machine without froe. Its one rule: each observed write
of a verb must be in that verb's `atomic_writes` in the manifest. Nothing it says is evidence about froe.
usage (through FROE_BIN): check --strict-hubs MANIFEST --facts FACTS
"""
import json, sys, tomllib
manifest, facts = sys.argv[3], sys.argv[5]
verbs = {v["name"]: set(v["atomic_writes"]) for v in tomllib.load(open(manifest, "rb"))["verbs"]}
bad = [(f["verb"], w) for f in map(json.loads, open(facts)) for w in f["observed_writes"]
       if w not in verbs.get(f["verb"], set())]
print(f"stand-in, not froe: undeclared {bad}" if bad else "stand-in, not froe: facts verified")
sys.exit(1 if bad else 0)
