#!/usr/bin/env python3
"""Turns /tmp/sk2/perf/*.json (bench, tickbench, sk-bench) into the markdown tables of reports/PERF.md.

usage: python3 -I perf_tables.py <perf dir> [PERF.md]
With a PERF.md the text between <!-- PERF-TABLES:BEGIN --> and <!-- PERF-TABLES:END --> is replaced.
"""
import json
import os
import sys

SCENES = ["busy_6.1", "hardwork_9.1", "zen_5.1", "busy_onboarding_1.7"]
SCENARIOS = ["idle", "start"]
VARIANTS = [("tride-bg", "Tride (background tick)"), ("tride-sync", "Tride (sync tick)"), ("ours", "Ours")]


def load(path):
    try:
        with open(path) as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def stat(doc, name):
    return ((doc or {}).get("metrics") or {}).get(name)


def cell(doc, name, digits=3):
    s = stat(doc, name)
    if not s or not s.get("n"):
        return "n/a"
    return f"{s['mean']:.{digits}f} / {s['p95']:.{digits}f} / {s['max']:.{digits}f}"


def mean(doc, name, digits=2):
    s = stat(doc, name)
    if not s or not s.get("n"):
        return "n/a"
    return f"{s['mean']:.{digits}f}"


def mb(value):
    return "n/a" if value is None else f"{value:.1f}"


def mem(doc, point, key="rssMb"):
    return ((doc or {}).get("memory") or {}).get(point, {}).get(key)


def delta(doc, a, b, key="rssMb"):
    x, y = mem(doc, a, key), mem(doc, b, key)
    return None if x is None or y is None else y - x


def kib(value):
    return "n/a" if value is None else f"{value / 1024:.1f}"


def pipeline_table(perf, scene, scenario, suffix=""):
    docs = {v: load(os.path.join(perf, f"{scene}__{v}__{scenario}{suffix}.json")) for v, _ in VARIANTS}
    if not any(docs.values()):
        return None
    head = "| metric (ms unless noted; mean / p95 / max) | " + " | ".join(label for _, label in VARIANTS) + " |"
    lines = [head, "|---|" + "---|" * len(VARIANTS)]

    def row(label, fn):
        lines.append(f"| {label} | " + " | ".join(fn(docs[v]) for v, _ in VARIANTS) + " |")

    row("sim = core tick + fetch/pull", lambda d: cell(d, "sim_ms"))
    row("  core tick only", lambda d: cell(d, "core_tick_ms"))
    row("  fetch over FFI / Tride pull", lambda d: cell(d, "ffi_fetch_ms"))
    row("sim + apply on the UI thread (Tride sync tickOnce; ours step total)", lambda d: cell(d, "sim_apply_ms") if stat(d, "sim_apply_ms") else cell(d, "step_total_ms"))
    row("apply + decode (Tride dispatch / our Kotlin decode)", lambda d: cell(d, "apply_decode_ms"))
    row("instance texture upload (ours)", lambda d: cell(d, "instance_upload_ms"))
    row("render submit (beginFrame..endFrame, incl. readPixels submit)", lambda d: cell(d, "render_submit_ms"))
    row("render submit + GPU + readback complete", lambda d: cell(d, "render_complete_ms"))
    row("UI-thread work per frame", lambda d: cell(d, "main_thread_ms"))
    row("process CPU ms per frame (all threads, serial run)", lambda d: "n/a" if not d else f"{d['cpuMsPerFrame']:.2f}")
    row("JVM allocation per frame, all threads (KiB)", lambda d: cell(d, "alloc_kb_all_threads", 1))
    row("JVM allocation per frame, UI thread (KiB)", lambda d: cell(d, "alloc_kb_main_thread", 1))
    row("GC count / ms in measured pass", lambda d: "n/a" if not d else f"{d['gcCount']} / {d['gcMillis']}")
    row("FFI bytes per frame (ours, counted)", lambda d: cell(d, "ffi_bytes_per_frame", 0))
    row("FFI calls per frame (ours)", lambda d: mean(d, "ffi_calls_per_frame", 1))
    row("instances per frame", lambda d: mean(d, "instances_per_frame", 0))
    row("Tride bg: wakes where the tick was unfinished (must be ~0 for a valid fixed-step run)", lambda d: "n/a" if not d else str((d.get("sideStats") or {}).get("prep_unfinished", "n/a")))
    row("layer states at the end (must match across sides)", lambda d: "n/a" if not d else (d.get("sideStats") or {}).get("layerStates", "n/a"))
    row("resolution scale reported by Tride", lambda d: "n/a" if not d else f"{(d.get('sideStats') or {}).get('resolutionScaleX', 'n/a')}")
    row("share of frames actually drawn", lambda d: mean(d, "frames_drawn", 3) if d and stat(d, "frames_drawn") else "1.000" if d else "n/a")
    row("load cold: engine+scene+first frame (ms)", lambda d: "n/a" if not d else f"{d['coldLoadMs'].get('total_incl_first_frame_ms', 0):.0f}")
    row("load warm, same process (ms)", lambda d: "n/a" if not d else f"{d['warmLoadMs'].get('total_incl_first_frame_ms', 0):.0f}")
    row("  phases (warm)", lambda d: "n/a" if not d else ", ".join(f"{k.replace('_ms', '')} {v:.0f}" for k, v in d["warmLoadMs"].items() if k != "total_incl_first_frame_ms"))
    row("RSS: process start / after load / end (MB)", lambda d: "n/a" if not d else " / ".join(mb(mem(d, p)) for p in ("processStart", "afterWarmLoad", "end")))
    row("RSS growth from load (MB)", lambda d: mb(delta(d, "processStart", "afterColdLoad")))
    row("JVM heap after load (MB)", lambda d: mb(mem(d, "afterWarmLoad", "heapUsedMb")))
    row("direct buffers after load (MB)", lambda d: mb(mem(d, "afterWarmLoad", "directBuffersMb")))
    return "\n".join(lines)


def core_table(perf, scene, scenario):
    ours = load(os.path.join(perf, f"core__{scene}__ours__{scenario}.json"))
    tride = load(os.path.join(perf, f"core__{scene}__tride__{scenario}.json"))
    jvm = load(os.path.join(perf, f"{scene}__ours__{scenario}.json"))
    if not (ours or tride):
        return None
    lines = ["| metric (mean / p95 / max) | Tride tride-core (JNA) | Ours sk-core (native Rust) | Ours via UniFFI/JVM (full pipeline run) |", "|---|---|---|---|"]
    lines.append(f"| tick (ms) | {cell(tride, 'tick_ms')} | {cell(ours, 'tick_ms')} | {cell(jvm, 'core_tick_ms')} |")
    lines.append(f"| pull everything the host reads (ms) | {cell(tride, 'pull_all_modules_ms')} | {cell(ours, 'pull_properties_ms')} props + {cell(ours, 'pull_module_transforms_ms')} modules | {cell(jvm, 'ffi_fetch_ms')} |")
    lines.append(f"| tick + pull (ms) | {cell(tride, 'tick_plus_pull_ms')} | {cell(ours, 'tick_plus_pull_ms')} | {cell(jvm, 'sim_ms')} |")
    lines.append(f"| instances | {mean(tride, 'instances', 0)} | {mean(ours, 'instances', 0)} | {mean(jvm, 'instances_per_frame', 0)} |")
    lines.append(f"| module transform bytes per tick | {cell(tride, 'module_transform_bytes', 0)} | {cell(ours, 'module_transform_bytes', 0)} | {cell(jvm, 'upload_bytes_per_frame', 0)} (uploaded) |")
    lines.append(f"| module color bytes per tick | {cell(tride, 'module_color_bytes', 0)} | computed {cell(ours, 'module_color_bytes_computed_not_fetched', 0)}, not fetched | not fetched |")
    lines.append(f"| property/mutation items per tick | {cell(tride, 'mutations_per_tick', 0)} | {cell(ours, 'property_count', 0)} | n/a |")
    lines.append(f"| property/mutation bytes per tick | {cell(tride, 'mutation_bytes_per_tick', 0)} (estimated wire size) | {cell(ours, 'property_bytes', 0)} | n/a |")
    lines.append(f"| node world bytes per tick | {cell(tride, 'node_world_bytes', 0)} | {cell(ours, 'world_bytes', 0)} | n/a |")
    lines.append(f"| layer states at the end | {(tride or {}).get('layerStates', 'n/a')} | {(ours or {}).get('layerStates', 'n/a')} | {((jvm or {}).get('sideStats') or {}).get('layerStates', 'n/a')} |")
    lines.append(f"| load cold / warm (ms) | {fmt2(tride, 'coldLoadMs', 'warmLoadMs')} | {fmt2(ours, 'coldLoadMs', 'warmLoadMs')} | see pipeline table |")
    rss = lambda d: "n/a" if not d else " / ".join(mb((d.get("rssMb") or {}).get(k)) for k in ("afterKitOnly", "processStart", "afterColdLoad", "afterWarmLoad", "end") if k in (d.get("rssMb") or {}))
    lines.append(f"| RSS MB (start / after load / end) | {rss(tride)} (JVM + TrideKit natives) | {rss(ours)} | see pipeline table |")
    kinds = (tride or {}).get("mutationKinds")
    if kinds:
        lines.append("")
        lines.append("Tride mutation items by pointer root over the measured pass: " + ", ".join(f"`{k or '(empty)'}` {v}" for k, v in kinds.items()))
    return "\n".join(lines)


def fmt2(doc, a, b):
    if not doc:
        return "n/a"
    return f"{doc[a]:.1f} / {doc[b]:.1f}"


def assets_table(perf):
    lines = [
        "| scene | .trd raw (stored) | .trd deflated | our folder raw | our folder deflated | our .filamat raw (mesh + instanced) | .trd entries under assets/ | our assets | manifest .trd / ours |",
        "|---|---|---|---|---|---|---|---|---|",
    ]
    for scene in SCENES:
        doc = load(os.path.join(perf, f"{scene}__ours__idle.json")) or load(os.path.join(perf, f"{scene}__tride-bg__idle.json"))
        if not doc:
            continue
        a = doc["assets"]
        trd, folder = a["trd"], a["sceneFolder"]
        groups = folder["groups"]
        filamat = groups.get("filamat", {}).get("rawBytes", 0) + groups.get("filamat_instanced", {}).get("rawBytes", 0)
        trd_assets = trd["groups"].get("assets", {}).get("uncompressedBytes", 0)
        trd_manifest = trd["groups"].get("(root)", {}).get("uncompressedBytes", 0)
        lines.append(
            f"| {scene} | {trd['uncompressedBytes'] / 1e6:.2f} MB | {trd.get('deflatedBytes', 0) / 1e6:.2f} MB | "
            f"{folder['rawBytes'] / 1e6:.2f} MB | {folder['deflatedBytes'] / 1e6:.2f} MB | {filamat / 1e6:.2f} MB | "
            f"{trd_assets / 1e6:.2f} MB | {groups.get('assets', {}).get('rawBytes', 0) / 1e6:.2f} MB | "
            f"{trd_manifest / 1e6:.2f} / {groups.get('manifest', {}).get('rawBytes', 0) / 1e6:.2f} MB |"
        )
    return "\n".join(lines)


def paced_table(perf):
    lines = ["| scene | Tride (background tick) CPU cores busy / ms per frame | Ours CPU cores busy / ms per frame | late frames T / O |", "|---|---|---|---|"]
    for scene in SCENES:
        sc = "idle" if scene == "busy_onboarding_1.7" else "start"
        t = load(os.path.join(perf, f"{scene}__tride-bg__{sc}.json"))
        o = load(os.path.join(perf, f"{scene}__ours__{sc}__paced.json"))
        if not (t or o):
            continue
        f = lambda d: "n/a" if not d else f"{d['cpuCoresBusy']:.2f} / {d['cpuMsPerFrame']:.2f}"
        late = lambda d: "n/a" if not d else str(d["framesLate"])
        lines.append(f"| {scene} ({sc}) | {f(t)} | {f(o)} | {late(t)} / {late(o)} |")
    return "\n".join(lines)


def main():
    perf = sys.argv[1]
    out = []
    out.append("### Asset sizes\n\n" + assets_table(perf) + "\n")
    out.append("### CPU load at real-time 60 Hz pacing\n\n" + paced_table(perf) + "\n")
    for scene in SCENES:
        for scenario in SCENARIOS:
            core = core_table(perf, scene, scenario)
            pipe = pipeline_table(perf, scene, scenario)
            if not (core or pipe):
                continue
            out.append(f"### {scene}, scenario `{scenario}`\n")
            if core:
                out.append("Core only (no rendering):\n\n" + core + "\n")
            if pipe:
                out.append("Full pipeline at 540x960 (serial frames, one in flight):\n\n" + pipe + "\n")
    text = "\n".join(out)
    if len(sys.argv) > 2:
        path = sys.argv[2]
        doc = open(path).read()
        begin, end = "<!-- PERF-TABLES:BEGIN -->", "<!-- PERF-TABLES:END -->"
        a, b = doc.index(begin) + len(begin), doc.index(end)
        open(path, "w").write(doc[:a] + "\n\n" + text + "\n" + doc[b:])
    else:
        print(text)


if __name__ == "__main__":
    main()
