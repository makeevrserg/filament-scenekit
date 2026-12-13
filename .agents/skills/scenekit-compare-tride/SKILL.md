---
name: scenekit-compare-tride
description: 'Use when SceneKit must be compared with Tride or TrideKit on a real iPhone: speed, load time, memory, GPU, CPU, heat or picture, including phrases like compare with Tride, are we faster than TrideKit, TrideBench, bench.sh both. Not for proving a change keeps the look (scenekit-verify-look) or for Android profiling.'
---

# Compare SceneKit with TrideKit on iPhone

`scenekit-swift/Benchmarks/bench.sh` builds SceneKitBench and TrideBench in Release, plays the same `reference/trd/<scene>.trd` in both with the same harness, and writes `report.md`. iOS only: no Android or desktop Tride harness is tracked in this repo; say so if asked for those.

## 1. Preflight

```sh
.agents/skills/scenekit-compare-tride/scripts/preflight.sh
```
Any `FAIL` → show it with its fix, stop. It prints the `TEAM` to use (taken from earlier build logs).

## 2. Pick the scenario from the question

| Question | Command (from `scenekit-swift/Benchmarks`) |
|---|---|
| load time, first frame, memory | `TEAM=<t> RUNS=5 ./bench.sh both cold` |
| steady fps, hitches, GPU/CPU, start transition, resume | `TEAM=<t> FPS=30 ./bench.sh both session` (also `FPS=60`) |
| switching scenes, memory growth | `TEAM=<t> ./bench.sh both switch` |
| same picture | `TEAM=<t> ./bench.sh both look` |
| heat over time, or numbers in Tride Bench's report format | `TEAM=<t> ./bench.sh both heat busy` (about 2.5 h per scene) |

Optional third argument limits scenes: `busy`, `busy,zen`. Default is all three. `scenekit` or `tride` instead of `both` runs one side only (no comparison).

Before a long run, a 5-minute smoke of the same scenario catches setup errors: `heat` with `REST_SECONDS=30 HEAT_WORK_SECONDS=60 RUNS=1`, `session` with `WORK_SECONDS=10`, `soak` with `SOAK_MINUTES=1`.

## 3. Run

- Runs take minutes to tens of minutes: start with `nohup … > /tmp/bench.log 2>&1 &` and poll `tail /tmp/bench.log`.
- The script ends with `results: <folder>`. No such line, or `failed` lines → show the tail of the log and the folder's `build-*.log`, stop.
- The phone is shared: if the shell refuses with `this agent holds no iphone`, take the lease first (`lease.sh acquire iphone-N <key>`, release after). Do not touch it during a run, and say when a run will take it. Both apps install as `dev.scenekit.bench`; `CLEAN=1` uninstalls only that app.

## 4. Read the result

Read `<folder>/report.md` (`python3 compare.py <folder>` rebuilds it). Report per scene and phase, SceneKit vs Tride, the medians that answer the question, plus device, iOS, thermal and run count from the header.

- Run 1 after install with `CLEAN=1` includes Metal shader compile on our side (seconds); report it apart from runs 2…N.
- GPU ms is at the current GPU clock: read it with fps and hitches, never alone.
- `heat` also writes `<folder>/reports/<day>/<sha256>.json` (Tride Bench format, rebuilt by `python3 heat_report.py <folder> --trd-dir reference/trd`). Tride's `node tools/bench/bench-compare.mjs <folder>/reports` gives the A/B verdict table; it needs Tride's `verdict.mjs` and `summary.ts` next to it, which this repo does not have.
- `heat` on a cable is a charger run, and auto-brightness changes the screen load: name both in the summary (`conditionsStart` / `conditionsEnd` in the JSON).
- `look` can log `rendered but not presented within 5 s`: the scene is paused until stepped, so only the load line misses `firstFrameMs`; the stills are fine.
- `look` PSNR compares device screenshots; a low PSNR is not proof of a different picture. Open `look-<shot>.png` before claiming a difference, and send real look questions to `scenekit-verify-look`.
- A difference smaller than the spread between runs is not a result.

## 5. Save

Write a short summary (commands, folder, table, what was not run) to `.ignore/reports/compare-tride-<date>.md`.

## Always

- Earlier runs live in `.ignore/bench/`; reuse them when the question is about the same build instead of rerunning.
- Never claim numbers for a scenario that did not finish.
