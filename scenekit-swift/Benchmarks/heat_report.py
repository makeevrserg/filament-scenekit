#!/usr/bin/env python3
import argparse
import hashlib
import json
import re
import shutil
import subprocess
import sys
from datetime import date
from pathlib import Path

FLAGSHIPS = [
    {"slot": "busy", "version": "6.3", "sha256": "e66a6250d91ba6d3669feef488d168d8f73e3dafd34a814b4e9825138cb9a28e"},
    {"slot": "hardwork", "version": "9.3", "sha256": "106e8f445615edf67aab6f0c298e8541fbd7c451909903f40bf93213fcd8f096"},
    {"slot": "zen", "version": "5.3", "sha256": "873e46a3bfd45435f21dd1e05fdd83bea345144f7a6a36e31898729562a12283"},
]
THERMAL = ["nominal", "fair", "serious", "critical"]
RATES = {"cpuMs": "cpuMsPerS", "mainCpuMs": "mainCpuMsPerS", "tickMs": "tickMsPerS"}
COUNTS = {"droppedByGpu": "framesDroppedByGpu", "vsyncsMissed": "vsyncsMissed", "stepsLate": "stepsLate"}


def r3(value):
    return round(value, 3)


def aggregate(rows, label):
    seconds = sum(r["dt"] for r in rows)
    frames = sum(r["frames"] for r in rows)
    out = {"label": label, "fromS": None, "toS": r3(rows[-1]["t"]), "seconds": r3(seconds)}
    out["fps"] = r3(frames / seconds) if seconds else None
    out["frameMs"] = r3(1000 * seconds / frames) if frames else None
    gpu = [r["gpuMs"] for r in rows if "gpuMs" in r]
    if gpu:
        out["gpuMsAvg"] = r3(sum(gpu) / len(gpu))
        out["gpuMsMax"] = r3(max(gpu))
    for key, name in RATES.items():
        values = [r[key] for r in rows if key in r]
        if len(values) == len(rows) and seconds:
            out[name] = r3(sum(values) / seconds)
    for key, name in COUNTS.items():
        values = [r[key] for r in rows if key in r]
        if len(values) == len(rows):
            out[name] = sum(values)
    thermal = {}
    for r in rows:
        thermal[r["thermal"]] = r3(thermal.get(r["thermal"], 0) + r["dt"])
    out["thermalSeconds"] = thermal
    out["thermalWorst"] = max(thermal, key=lambda s: THERMAL.index(s) if s in THERMAL else -1)
    out["batteryFrom"] = rows[0].get("battery")
    out["batteryTo"] = rows[-1].get("battery")
    out["pixelScales"] = sorted({r["pixelScale"] for r in rows if "pixelScale" in r})
    out["targetFps"] = sorted({r["fps"] for r in rows if "fps" in r})
    if "workElapsed" in rows[0]:
        out["workElapsedFrom"] = rows[0]["workElapsed"]
        out["workElapsedTo"] = rows[-1]["workElapsed"]
    return out


def minutes(rows):
    groups = {}
    for index, r in enumerate(rows):
        groups.setdefault(index // 60, []).append(r)
    out = []
    previous = 0
    for index in sorted(groups):
        m = aggregate(groups[index], f"minute {index + 1}")
        m["fromS"] = r3(previous)
        previous = groups[index][-1]["t"]
        out.append(m)
    return out


def phases(rows):
    out = []
    previous = 0
    for name in dict.fromkeys(r["phase"] for r in rows):
        own = [r for r in rows if r["phase"] == name and r.get("inWindow", True)]
        m = aggregate(own, name)
        m["fromS"] = r3(previous)
        previous = own[-1]["t"]
        out.append({"drive": name, "metrics": m, "name": name,
                    "warmupFromS": m["fromS"], "windowFromS": m["fromS"], "windowToS": m["toS"]})
    return out


def thermal_series(rows):
    points, transitions, last, mark = [], [], None, 0
    for r in rows:
        state = r["thermal"]
        if state != last:
            transitions.append({"state": state, "t": 0 if last is None else r3(r["t"] - r["dt"])})
            last = state
        if not points or r["t"] >= mark:
            points.append({"state": state, "t": 0 if not points else r3(r["t"])})
            mark = (len(points)) * 10
    totals = {}
    for r in rows:
        totals[r["thermal"]] = r3(totals.get(r["thermal"], 0) + r["dt"])
    return points, transitions, totals


def self_check(path):
    report = json.loads(Path(path).read_text())
    keys = ["seconds", "fps", "frameMs", "gpuMsAvg", "gpuMsMax", "tickMsPerS", "cpuMsPerS", "mainCpuMsPerS",
            "framesDroppedByGpu", "vsyncsMissed", "stepsLate", "thermalWorst", "toS", "fromS"]
    checked = 0
    for scene in report["scenes"]:
        rows = scene["seconds"]
        pairs = list(zip(minutes(rows), scene["minutes"]))
        pairs += [(ours["metrics"], theirs["metrics"]) for ours, theirs in zip(phases(rows), scene["phases"])]
        for ours, theirs in pairs:
            for key in keys:
                if key not in theirs:
                    continue
                a, b = ours.get(key), theirs[key]
                same = a == b if isinstance(b, str) else a is not None and abs(a - b) <= 0.002
                if not same:
                    sys.exit(f"self-check failed: {scene['scene']['name']} {theirs['label']} {key}: ours {a}, theirs {b}")
                checked += 1
        _, transitions, totals = thermal_series(rows)
        if transitions != scene["thermalTransitions"] or any(abs(totals[k] - v) > 0.01 for k, v in scene["thermalSeconds"].items()):
            sys.exit(f"self-check failed: {scene['scene']['name']} thermal timeline")
    print(f"self-check ok: {checked} values match {path}")


def launches(path):
    current = None
    for line in path.read_text().splitlines():
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        kind = event.get("kind", "")
        if kind == "heat-start":
            current = {"lib": event["lib"], "run": event.get("run"), "start": event, "seconds": [], "scenes": [], "end": None}
            yield current
        elif current is None:
            continue
        elif kind == "heat-second":
            current["seconds"].append(event)
        elif kind == "heat-scene":
            current["scenes"].append(event)
        elif kind == "heat-end":
            current["end"] = event


def git(repo, *args):
    return subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True).stdout.strip()


def runtimes(repo, here):
    head = git(repo, "rev-parse", "HEAD")
    dirty = bool(git(repo, "status", "--porcelain", "--", "core", "scenekit-swift/Sources"))
    built = git(repo, "log", "-1", "--format=%cI")
    tride_version = re.search(r"exactVersion:\s*(\S+)", (here / "TrideBench/project.yml").read_text()).group(1)
    return {
        "scenekit": {"id": "scenekit", "name": f"scenekit {head[:9]}{'+dirty' if dirty else ''}",
                     "version": f"scenekit-{head[:9]}", "build": "tree", "baseRelease": None,
                     "coreCommit": head, "builtAt": built, "formatVersion": None,
                     "source": "filament-scenekit: sk-core, SceneKitRenderer, Filament 1.83.0-fork2.3 (busy-app/filament)"},
        "tride": {"id": "release", "name": tride_version, "version": tride_version, "build": "release",
                  "baseRelease": tride_version, "coreCommit": None, "builtAt": None, "formatVersion": None,
                  "source": f"TrideKit {tride_version} from github.com/trideapp/tride-ios"},
    }, head, bool(git(repo, "status", "--porcelain"))


def scene_info(trd, runtime):
    data = trd.read_bytes()
    sha = hashlib.sha256(data).hexdigest()
    slot = trd.stem
    flagship = next((f for f in FLAGSHIPS if f["sha256"] == sha), None)
    label = f"{slot} {flagship['version']} (flagship, {sha[:8]})" if flagship else f"{slot}, own file: {trd.name}, {sha[:8]}"
    return {"bytes": len(data), "fileName": trd.name, "flagship": flagship, "label": label, "name": slot,
            "origin": "default" if flagship else "custom", "sceneId": sha[:8], "sha256": sha, "slot": slot,
            "timerMode": "interval", "tride": runtime}


def build(out, trd_dir, args):
    here = Path(__file__).resolve().parent
    repo = here.parent.parent
    infos, head, dirty = runtimes(repo, here)
    found = [l for f in sorted(out.glob("*-heat.jsonl")) for l in list(launches(f)) if l["scenes"]]
    found.sort(key=lambda l: l["scenes"][0].get("startedAt", ""))
    if not found:
        sys.exit(f"no finished heat launches in {out}")
    scenes = []
    for launch in found:
        for s in launch["scenes"]:
            rows = [r for r in launch["seconds"] if r["scene"] == s["scene"]]
            entry = {k: s[k] for k in ("conditionsStart", "conditionsEnd", "cooling", "finaleStartS", "inputWrites",
                                       "interruptions", "lengthS", "loadMs", "startedAt") if k in s}
            entry["scene"] = scene_info(trd_dir / f"{s['scene']}.trd", infos[launch["lib"]])
            if "error" in s or not rows:
                entry["error"] = s.get("error", "no samples")
                scenes.append(entry)
                continue
            for r in rows:
                for key in ("kind", "lib", "scenario", "targetFps", "at", "run", "scene"):
                    r.pop(key, None)
            points, transitions, totals = thermal_series(rows)
            entry.update({"minutes": minutes(rows), "phases": phases(rows), "seconds": rows, "thermal": points,
                          "thermalSeconds": totals, "thermalTransitions": transitions,
                          "quality": [{"fps": args.fps, "hiddenAtCritical": False, "pixelScale": args.scale,
                                       "t": 0, "thermal": rows[0]["thermal"]}]})
            scenes.append(entry)
    target = (args.rest, args.work, args.finale, args.fps, args.scale) == (600, 888, 10, 30, 2)
    report = {
        "bench": {"app": "SceneKit Bench (filament-scenekit heat)", "appVersion": "0.1.0", "benchCommit": head,
                  "benchDirty": dirty, "configuration": "Release",
                  "measuredBy": "the filament-scenekit bench harness: presents and GPU time from CAMetalLayer and MTLCommandBuffer hooks"},
        "benchProtocol": {"fps": args.fps, "name": "heat",
                          "overrides": {} if target else {"restS": args.rest, "workS": args.work, "finaleS": args.finale},
                          "phases": [{"drive": "work", "name": "work", "warmupS": 0, "windowS": args.work,
                                      "workElapsedFromEndS": args.work},
                                     {"drive": "finale", "name": "finale", "warmupS": 0}],
                          "pixelScale": args.scale, "preset": "target" if target else "custom", "quality": "fixed",
                          "restBeforeFirst": True, "restS": args.rest,
                          "title": f"{'Target' if target else 'Custom'}: scale {args.scale:g}, {args.fps} fps"},
        "conditionsEnd": (found[-1]["end"] or {}).get("conditions"),
        "conditionsStart": found[0]["start"].get("conditions"),
        "createdAt": found[0]["start"]["conditions"]["at"],
        "device": found[0]["start"]["device"],
        "kind": "tride-bench-report",
        "scenes": scenes,
        "schemaVersion": 1,
        "status": "complete" if all(l["end"] for l in found) and not any("error" in s for s in scenes) else "stopped",
        "tride": infos[found[0]["lib"]],
    }
    data = (json.dumps(report, indent=2, sort_keys=True) + "\n").encode()
    shutil.rmtree(out / "reports", ignore_errors=True)
    folder = out / "reports" / date.today().isoformat()
    folder.mkdir(parents=True, exist_ok=True)
    path = folder / f"{hashlib.sha256(data).hexdigest()}.json"
    path.write_bytes(data)
    print(f"report: {path} ({len(scenes)} scene runs)")
    (out / "report.md").write_text(markdown(report, path))


def markdown(report, path):
    columns = [("fps", "fps"), ("frameMs", "frame ms"), ("gpuMsAvg", "GPU ms"), ("gpuMsMax", "GPU max ms"),
               ("tickMsPerS", "tick ms/s"), ("cpuMsPerS", "CPU ms/s"), ("vsyncsMissed", "vsyncs missed"),
               ("framesDroppedByGpu", "dropped by GPU")]
    d = report["device"]
    lines = [f"# heat: {d['model']}, iOS {d.get('systemVersion')}, {report['benchProtocol']['title']}", "",
             f"Report `{path.name}`, status {report['status']}. Median over runs (n). Tride Bench format: `{path}`.", ""]
    for err in [s for s in report["scenes"] if "error" in s]:
        lines.append(f"- error {err['scene']['tride']['id']} {err['scene']['name']}: {err['error']}")
    groups = {}
    for s in report["scenes"]:
        if "error" in s:
            continue
        for p in s["phases"]:
            groups.setdefault((s["scene"]["name"], p["name"], s["scene"]["tride"]["name"]), []).append((s, p["metrics"]))
    lines += ["| scene | phase | runtime | n | " + " | ".join(t for _, t in columns) + " | worst heat | first fair, s | load ms |",
              "|" + "---|" * (len(columns) + 7)]
    for (scene, phase, runtime), runs in groups.items():
        cells = [median([m.get(k) for _, m in runs]) for k, _ in columns]
        worst = max((m["thermalWorst"] for _, m in runs), key=THERMAL.index)
        fair = [next((t["t"] for t in s["thermalTransitions"] if t["state"] != "nominal"), None) for s, _ in runs]
        load = median([s.get("loadMs") for s, _ in runs])
        lines.append(f"| {scene} | {phase} | {runtime} | {len(runs)} | " + " | ".join(cells) +
                     f" | {worst} | {', '.join('never' if f is None else str(round(f)) for f in fair)} | {load} |")
    return "\n".join(lines) + "\n"


def median(values):
    values = sorted(v for v in values if v is not None)
    if not values:
        return "-"
    mid = len(values) // 2
    value = values[mid] if len(values) % 2 else (values[mid - 1] + values[mid]) / 2
    return f"{value:.2f}" if isinstance(value, float) else str(value)


def main():
    parser = argparse.ArgumentParser(description="Build a tride-bench-report v1 from heat bench logs.")
    parser.add_argument("out", nargs="?")
    parser.add_argument("--self-check", metavar="TRIDE_REPORT")
    parser.add_argument("--trd-dir")
    parser.add_argument("--rest", type=int, default=600)
    parser.add_argument("--work", type=int, default=888)
    parser.add_argument("--finale", type=int, default=10)
    parser.add_argument("--fps", type=int, default=30)
    parser.add_argument("--scale", type=float, default=2)
    args = parser.parse_args()
    if args.self_check:
        self_check(args.self_check)
        return
    if not args.out or not args.trd_dir:
        parser.error("out and --trd-dir are required")
    build(Path(args.out), Path(args.trd_dir), args)


if __name__ == "__main__":
    main()
