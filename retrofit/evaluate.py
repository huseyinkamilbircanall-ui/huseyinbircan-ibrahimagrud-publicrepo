"""Run from the package root after cargo build, or pass a binary path."""
import csv
import io
import subprocess
import sys
from pathlib import Path
from statistics import mean

binary = Path(sys.argv[1] if len(sys.argv)>1 else "target/debug/retrofit").resolve()


def replay(name):
    result = subprocess.run([binary, f"kits/{name}.csv"], check=True,
                            capture_output=True, text=True)
    return list(csv.DictReader(io.StringIO(result.stdout)))


rows = replay("load")
if rows != replay("words") or len(rows) != 40:
    raise SystemExit("Capture mismatch")
actions = [(i, int(r["review_delta"])) for i, r in enumerate(rows)
           if int(r["review_delta"])]
if len(actions) != 2 or not (12 <= actions[0][0] < 22 and actions[0][1] == 1
                             and 30 <= actions[1][0] < 40 and actions[1][1] == -1):
    raise SystemExit(f"Unexpected recommendations {actions}")
print("Equivalent captures, 40 ticks")
print("Baseline recommendations", sum(int(r["baseline_delta"]) != 0 for r in rows))
print("Filtered recommendations (tick, delta)", actions)
for key in ["next_estimate", "load_pct"]:
    error = mean(abs(float(a[key]) - int(b["load_pct"]))
                 for a, b in zip(rows, rows[1:]))
    print(f"{key} one-step mean absolute error = {error:.2f} percentage points")
