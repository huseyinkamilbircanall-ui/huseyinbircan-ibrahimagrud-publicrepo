"""Local JSON-lines to Motion Lab. Python 3, no dependencies."""
import math
import socket
import time
import sys
import json

sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)


def normalize(v):
    norm = math.hypot(*v)
    if not math.isfinite(norm) or norm < 1e-8:
        raise ValueError("Degenerate orientation")
    return [x / norm for x in v]


def orientation(data):
    if isinstance(data, list) and len(data) == 4:
        return normalize(data)
    if "wxyz" in data:
        w, x, y, z = data["wxyz"]
        return normalize([x, y, z, w])
    # A pair of optical markers on a limb pointing down in neutral.
    a, b = data["markers"]
    x, y, z = normalize([b[i]-a[i] for i in range(3)])
    if y > 0.999999:
        return [1, 0, 0, 0]
    return normalize([-z, 0, x, 1-y])


def packet(data):
    x, y, z = data.get("root", [0, 0, 0])
    fields = [str(int(data["ms"])), str(x), str(y), str(z)]
    for name, value in data["segments"].items():
        if not name.replace("_", "").isalnum():
            raise ValueError("Invalid joint name")
        fields.append(name + ":" + ":".join(f"{n:.8g}" for n in orientation(value)))
    return ",".join(fields).encode("ascii")


def demo():
    start = time.monotonic()
    while True:
        t = time.monotonic()-start
        a = 0.6 + 0.5 * math.sin(3*t)
        yield {"ms": round(t*1000), "segments": {
            "pelvis": [0,0,0,1], "chest": {"wxyz": [1,0,0,0]},
            "left_shoulder": {"markers": [[0,0,0], [math.sin(a),-math.cos(a),0]]},
            "left_elbow": [0,0,math.sin(a/2+0.65),math.cos(a/2+0.65)]}}
        time.sleep(1/60)


if __name__ == "__main__":
    stream = demo() if "--demo" in sys.argv else (json.loads(s) for s in sys.stdin)
    try:
        for sample in stream:
            sock.sendto(packet(sample), ("127.0.0.1", 49160))
    except KeyboardInterrupt:
        pass
