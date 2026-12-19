"""Reference calculation and optional independent Rust trace comparison."""
import csv
import subprocess
import sys
from pathlib import Path
from statistics import pstdev


def simulate(starts):
    trace = [0] * 1022
    for start in starts:
        for iteration in range(50):
            base = start + 20 * iteration
            for offset, kw in enumerate([100] * 12 + [40] * 8):
                trace[base + offset] += kw
    return trace


def metrics(trace):
    interior = trace[21:1001]
    return (max(trace), max(interior) - min(interior), round(pstdev(interior), 2),
            max(abs(b-a) for a, b in zip(trace, trace[1:])) * 100,
            sum(trace) / 360000)


sync = simulate([1]*8)
spread = simulate([1, 3, 6, 8, 11, 13, 16, 18])
rows = [(10*i, a, b) for i, (a, b) in enumerate(zip(sync, spread))]
if len(sys.argv) > 1:
    output = subprocess.check_output([Path(sys.argv[1]).resolve(), "--power"], text=True)
    parsed = csv.reader(output.splitlines())
    if next(parsed) != ["ms", "sync_kw", "stagger_kw"] or [
        tuple(map(int, row)) for row in parsed
    ] != rows:
        raise SystemExit("Trace mismatch")
    print("Rust and Python agree on all samples")
print("case,peak_kW,interior_swing_kW,interior_std_kW,max_ramp_kW_s,energy_kWh")
for name, data in [("sync", sync), ("spread", spread)]:
    print(name, *metrics(data), sep=",")
if sum(sync) != sum(spread) or sum(sync) != 608000:
    raise SystemExit("Energy accounting failed")
