#!/usr/bin/env python3
import json
import re
import statistics
import subprocess
import sys
from pathlib import Path

LOAD = [
    ("loadMs", "load ms"),
    ("firstRenderMs", "first render ms"),
    ("firstFrameMs", "first frame ms"),
    ("launchToFirstFrameMs", "launch to frame ms"),
    ("swapGapMs", "swap gap ms"),
    ("memMB", "mem MB"),
]
PACING = [
    ("fps", "fps"),
    ("rendered", "rendered/s"),
    ("p50", "p50 ms"),
    ("p95", "p95 ms"),
    ("maxMs", "max ms"),
    ("hitches", "hitches"),
    ("gaps50", "> 50 ms"),
    ("mainLate", "main late"),
    ("firstPresentMs", "first present ms"),
]
COST = [
    ("gpuMsPerFrame", "GPU ms/frame"),
    ("cpuPct", "CPU %"),
    ("mainCpuPct", "main CPU %"),
    ("wakeups", "wakeups/s"),
    ("idleWakeups", "idle wakeups/s"),
    ("energyMw", "energy mW"),
    ("memMB", "mem MB"),
    ("thermalEnd", "thermal"),
]
SOAK = ["fps", "hitches", "gpuMsPerFrame", "cpuPct", "energyMw"]


def records(folder):
    for path in sorted(folder.glob("*.jsonl")):
        for line in path.read_text(errors="replace").splitlines():
            if line.startswith("{"):
                try:
                    yield json.loads(line)
                except json.JSONDecodeError:
                    pass


def median(rows, field):
    values = [row[field] for row in rows if field in row]
    return round(statistics.median(values), 1) if values else ""


def table(title, rows, columns, case):
    groups = {}
    for row in rows:
        groups.setdefault(case(row), {}).setdefault(row["lib"], []).append(row)
    lines = [f"## {title}", "", "| case | lib | n | " + " | ".join(name for _, name in columns) + " |"]
    lines.append("|" + "---|" * (len(columns) + 3))
    for key, libs in groups.items():
        for lib in sorted(libs):
            values = " | ".join(str(median(libs[lib], field)) for field, _ in columns)
            lines.append(f"| {key} | {lib} | {len(libs[lib])} | {values} |")
    return lines + [""]


def load_case(row):
    first = " first run" if row["scenario"] == "cold" and row.get("run") == "1" else ""
    return f"{row['scenario']} {row['targetFps']}fps {row['scene']}{first}"


def window_case(row):
    return f"{row['scenario']} {row['targetFps']}fps {row['scene']} {row['label']}"


def soak(rows):
    groups = {}
    for row in rows:
        groups.setdefault((row["targetFps"], row["scene"], row["lib"]), []).append(row)
    if not groups:
        return []
    header = " | ".join(f"{field} first 5 / last 5" for field in SOAK)
    lines = ["## Soak", "", f"| case | lib | min | {header} | thermal per minute | battery |"]
    lines.append("|" + "---|" * (len(SOAK) + 5))
    for (fps, scene, lib), minutes in groups.items():
        minutes.sort(key=lambda row: row["label"])
        head, tail = minutes[:5], minutes[-5:]
        values = " | ".join(f"{median(head, field)} / {median(tail, field)}" for field in SOAK)
        timeline = "".join(str(row["thermalEnd"]) for row in minutes)
        battery = f"{minutes[0].get('battery', '')} → {minutes[-1].get('battery', '')}"
        lines.append(f"| soak {fps}fps {scene} | {lib} | {len(minutes)} | {values} | {timeline} | {battery} |")
    return lines + [""]


def look(folder):
    lines = ["## Look", "", "| shot | PSNR dB |", "|---|---|"]
    for ours in sorted(folder.glob("scenekit-*.png")):
        shot = ours.stem.removeprefix("scenekit-")
        theirs = folder / f"tride-{shot}.png"
        if not theirs.exists():
            continue
        psnr = subprocess.run(
            ["ffmpeg", "-hide_banner", "-i", ours, "-i", theirs, "-lavfi", "psnr", "-f", "null", "-"],
            capture_output=True,
            text=True,
        )
        match = re.search(r"average:(\S+)", psnr.stderr)
        subprocess.run(
            [
                "ffmpeg", "-y", "-loglevel", "error", "-i", ours, "-i", theirs, "-filter_complex",
                "[0:v]format=rgb24,split[a][a2];[1:v]format=rgb24,split[b][b2];"
                "[a2][b2]blend=all_mode=difference[d];[a][b][d]hstack=inputs=3,scale=iw/3:-1",
                folder / f"look-{shot}.png",
            ],
            check=False,
        )
        lines.append(f"| {shot} | {match.group(1) if match else 'n/a'} |")
    return lines + [""] if len(lines) > 4 else []


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: compare.py <results folder>")
    folder = Path(sys.argv[1])
    rows = list(records(folder))
    report = []
    for start in (row for row in rows if row["kind"] == "start"):
        report.append(
            f"- {start['lib']} run {start.get('run', '')}: {start['device']} iOS {start['os']}, {start['pixels']} px, "
            f"{start['screenHz']} Hz, low power {start['lowPower']}, thermal {start['thermal']}, "
            f"battery {start.get('battery', '')}% charging {start.get('charging', '')}, "
            f"brightness {start.get('brightness', '')}"
        )
    report += [f"- error {row['lib']} {row.get('scene', '')}: {row['message']}" for row in rows if row["kind"] == "error"]
    report.append("")
    windows = [row for row in rows if row["kind"] == "window" and row["scenario"] != "soak"]
    report += table("Load", [row for row in rows if row["kind"] == "load"], LOAD, load_case)
    report += table("Pacing", windows, PACING, window_case)
    report += table("Cost", windows, COST, window_case)
    report += soak([row for row in rows if row["kind"] == "window" and row["scenario"] == "soak"])
    report += look(folder)
    text = "\n".join(report)
    (folder / "report.md").write_text(text)
    print(text)


if __name__ == "__main__":
    main()
