"""Report files changed since the last recorded Blood source inventory."""
from hashlib import sha256
from pathlib import Path
import json

root = Path(__file__).resolve().parent
baseline = root / "blood-sources.json"


def inventory(source):
    files = {p.name: sha256(p.read_bytes()).hexdigest() for p in sorted(source.glob("*.blood"))}
    for name in ("icons.blood", "placement.blood", "popover.blood", "focus.blood", "alert.blood", "surfaces.blood"):
        path = source.parent / "examples/gallery" / name
        if path.exists():
            files[f"../examples/gallery/{name}"] = sha256(path.read_bytes()).hexdigest()
    return files


def changes(before, after):
    for name in sorted(before.keys() | after.keys()):
        if name not in before:
            yield name, "added"
        elif name not in after:
            yield name, "removed"
        elif before[name] != after[name]:
            yield name, "changed"


def report(source):
    current = inventory(source)
    previous = json.loads(baseline.read_text())
    pending = list(changes(previous, current))
    for name, kind in pending:
        print(f"Review {kind} Blood source: plasma/{name}")
    print(f"{len(current)} Blood sources, {len(pending)} pending review")
    return pending


def record_review(source, names):
    current = inventory(source)
    previous = json.loads(baseline.read_text())
    pending = dict(changes(previous, current))
    for name in names:
        if name not in pending:
            raise SystemExit(f"No pending change for {name}")
        if name in current:
            previous[name] = current[name]
        else:
            del previous[name]
    baseline.write_text(json.dumps(previous, indent=2, sort_keys=True) + "\n")
