import Foundation
import QuartzCore
import SwiftUI
import UIKit

enum BenchValue {
    case bool(Bool)
    case number(Double)
    case text(String)
}

struct BenchError: Error, CustomStringConvertible {
    let description: String
}

struct BenchCounters {
    var tickMs: Double?
    var droppedByGpu: Int?
    var stepsLate: Int?
}

@MainActor
protocol BenchBackend: AnyObject {
    var library: String { get }
    var fps: Int { get set }
    var pixelScale: CGFloat? { get set }
    func load(_ name: String) async throws
    func surface() -> AnyView
    func play()
    func stop()
    func set(_ name: String, _ value: BenchValue) throws
    func fire(_ name: String) throws
    func step(_ seconds: Double) async
    func counters() async -> BenchCounters
}

@MainActor
@Observable
final class BenchRunner {
    let backend: BenchBackend
    private(set) var surfaceID = 0
    @ObservationIgnored private let scenario: String
    @ObservationIgnored private let scenes: [String]
    @ObservationIgnored private let runIndex: String?
    @ObservationIgnored private let workSeconds: Int
    @ObservationIgnored private let stillSeconds: Int
    @ObservationIgnored private let thermalWait: Int
    @ObservationIgnored private let soakMinutes: Int
    @ObservationIgnored private let restSeconds: Int
    @ObservationIgnored private let heatWorkSeconds: Int
    @ObservationIgnored private let finaleSeconds: Int
    @ObservationIgnored private var interruptions: [String] = []
    @ObservationIgnored private var sceneClock: CFTimeInterval = 0
    @ObservationIgnored private var layer = 0
    @ObservationIgnored private var lastStepStarted: CFTimeInterval = 0

    init(backend: BenchBackend) {
        let env = ProcessInfo.processInfo.environment
        self.backend = backend
        scenario = env["BENCH_SCENARIO"] ?? "session"
        scenes = (env["BENCH_SCENES"] ?? "busy,hardwork,zen").split(separator: ",").map(String.init)
        runIndex = env["BENCH_RUN"]
        workSeconds = Int(env["BENCH_WORK_SECONDS"] ?? "") ?? 60
        stillSeconds = Int(env["BENCH_STILL_SECONDS"] ?? "") ?? 6
        thermalWait = Int(env["BENCH_THERMAL_WAIT"] ?? "") ?? 600
        soakMinutes = Int(env["BENCH_SOAK_MINUTES"] ?? "") ?? 20
        backend.fps = Int(env["BENCH_FPS"] ?? "") ?? 60
        restSeconds = Int(env["BENCH_REST_SECONDS"] ?? "") ?? 600
        heatWorkSeconds = Int(env["BENCH_HEAT_WORK_SECONDS"] ?? "") ?? 888
        finaleSeconds = Int(env["BENCH_FINALE_SECONDS"] ?? "") ?? 10
        backend.pixelScale = Double(env["BENCH_PIXEL_SCALE"] ?? "").map { CGFloat($0) }
    }

    func start() async {
        setvbuf(stdout, nil, _IOLBF, 0)
        Probe.install()
        UIApplication.shared.isIdleTimerDisabled = true
        UIDevice.current.isBatteryMonitoringEnabled = true
        await coolDown()
        let screen = UIScreen.main
        emit([
            "kind": "start",
            "device": Probe.model,
            "os": UIDevice.current.systemVersion,
            "screenHz": screen.maximumFramesPerSecond,
            "pixels": "\(Int(screen.nativeBounds.width))x\(Int(screen.nativeBounds.height))",
            "lowPower": ProcessInfo.processInfo.isLowPowerModeEnabled,
            "thermal": thermal,
            "battery": battery,
            "charging": UIDevice.current.batteryState.rawValue,
            "brightness": round2(screen.brightness),
            "scenes": scenes.joined(separator: ","),
        ])
        switch scenario {
        case "cold":
            for name in scenes { await cold(name) }
        case "session":
            for name in scenes { await session(name) }
        case "switch":
            await switching()
        case "look":
            for name in scenes { await look(name) }
        case "soak":
            for name in scenes { await soak(name) }
        case "heat":
            watchInterruptions()
            emit(["kind": "heat-start", "device": deviceInfo(), "conditions": conditions()])
            for name in scenes { await heat(name) }
            emit(["kind": "heat-end", "conditions": conditions()])
        default:
            emit(["kind": "error", "message": "unknown scenario \(scenario)"])
        }
        emit(["kind": "done"])
        exit(0)
    }

    private func cold(_ name: String) async {
        guard await load(name, cold: true, prepare: { session(bindings: name); backend.play() }) else {
            return
        }
        await measure(name, "first", 5)
    }

    private func session(_ name: String) async {
        guard await load(name, prepare: { session(bindings: name); backend.play() }) else {
            return
        }
        try? await Task.sleep(for: .seconds(5))
        await measure(name, "idle", 15)
        fire("start")
        await measure(name, "start", 10)
        await measure(name, "work", workSeconds) { self.set("work_elapsed", .number($0)) }
        set("work_rest", .bool(true))
        await measure(name, "rest", 15)
        set("pause", .bool(true))
        await measure(name, "pause", 10)
        if name == "zen" {
            fire("finish")
            await measure(name, "finale", 10)
        }
        backend.stop()
        await measure(name, "stopped", 10)
        backend.play()
        await measure(name, "resumed", 5)
    }

    private func soak(_ name: String) async {
        guard await load(name, prepare: { session(bindings: name); backend.play() }) else {
            return
        }
        fire("start")
        for minute in 1...max(soakMinutes, 1) {
            await measure(name, String(format: "m%02d", minute), 60) { progress in
                self.set("work_elapsed", .number((Double(minute - 1) + progress) / Double(self.soakMinutes)))
            }
        }
    }

    private func heat(_ name: String) async {
        let restBegin = CACurrentMediaTime()
        try? await Task.sleep(for: .seconds(restSeconds))
        let cooling: [String: Any] = [
            "restBeforeS": CACurrentMediaTime() - restBegin,
            "waitedS": CACurrentMediaTime() - restBegin,
            "startThermal": thermalName,
        ]
        let startConditions = conditions()
        let startedAt = Date()
        interruptions = []
        let workFrom = 1 - Double(heatWorkSeconds) / 3600
        var inputWrites = 0
        let loadBegin = CACurrentMediaTime()
        guard await load(name, prepare: {
            session(bindings: name)
            set("work_elapsed", .number(workFrom))
            inputWrites += 1
            backend.play()
        }) else {
            emit(["kind": "heat-scene", "scene": name, "error": "load failed", "startedAt": iso(startedAt)])
            return
        }
        let loadMs = (CACurrentMediaTime() - loadBegin) * 1000
        fire("start")
        sceneClock = CACurrentMediaTime()
        await heatPhase(name, "work", heatWorkSeconds) { progress in
            let elapsed = workFrom + (1 - workFrom) * progress
            self.set("work_elapsed", .number(elapsed))
            inputWrites += 1
            return elapsed
        }
        let finaleStart = CACurrentMediaTime() - sceneClock
        set("work_elapsed", .number(1))
        inputWrites += 1
        if name == "zen" { fire("finish") }
        await heatPhase(name, "finale", finaleSeconds) { _ in 1 }
        emit([
            "kind": "heat-scene",
            "scene": name,
            "startedAt": iso(startedAt),
            "loadMs": loadMs,
            "cooling": cooling,
            "conditionsStart": startConditions,
            "conditionsEnd": conditions(),
            "finaleStartS": finaleStart,
            "lengthS": CACurrentMediaTime() - sceneClock,
            "inputWrites": inputWrites,
            "interruptions": interruptions,
        ])
        backend.stop()
    }

    private func heatPhase(_ scene: String, _ phase: String, _ seconds: Int, drive: (Double) -> Double) async {
        let clock = ContinuousClock()
        let origin = clock.now
        var previous = Counters.now()
        var counters = await backend.counters()
        var lastPresent: CFTimeInterval?
        let screenHz = Double(UIScreen.main.maximumFramesPerSecond)
        let due = max((screenHz / Double(backend.fps)).rounded(), 1)
        _ = Probe.drain()
        let total = max(seconds, 1)
        for second in 1...total {
            let elapsed = drive(Double(second - 1) / Double(total))
            try? await clock.sleep(until: origin + .seconds(second))
            let now = Counters.now()
            let next = await backend.counters()
            let log = Probe.drain()
            let times = presentTimes(log)
            var gaps = zip(times.dropFirst(), times).map { $0 - $1 }
            if let lastPresent, let first = times.first { gaps.append(first - lastPresent) }
            lastPresent = times.last ?? lastPresent
            let missed = gaps.reduce(0.0) { $0 + max(($1 * screenHz).rounded() - due, 0) }
            let dt = now.time - previous.time
            var sample: [String: Any] = [
                "kind": "heat-second",
                "scene": scene,
                "phase": phase,
                "t": now.time - sceneClock,
                "dt": dt,
                "fps": backend.fps,
                "frames": times.count,
                "cpuMs": (now.cpu - previous.cpu) * 1000,
                "mainCpuMs": (now.mainCpu - previous.mainCpu) * 1000,
                "vsyncsMissed": Int(missed),
                "thermal": thermalName,
                "battery": Double(UIDevice.current.batteryLevel),
                "workElapsed": elapsed,
                "inWindow": true,
            ]
            if let scale = backend.pixelScale { sample["pixelScale"] = Double(scale) }
            if !times.isEmpty { sample["gpuMs"] = log.gpuSeconds * 1000 / Double(times.count) }
            if let tick = next.tickMs, let before = counters.tickMs { sample["tickMs"] = tick - before }
            if let dropped = next.droppedByGpu, let before = counters.droppedByGpu { sample["droppedByGpu"] = dropped - before }
            if let late = next.stepsLate, let before = counters.stepsLate { sample["stepsLate"] = late - before }
            emit(sample)
            previous = now
            counters = next
        }
    }

    private func watchInterruptions() {
        let names: [Notification.Name] = [UIApplication.willResignActiveNotification, UIApplication.didEnterBackgroundNotification]
        for name in names {
            NotificationCenter.default.addObserver(forName: name, object: nil, queue: .main) { [weak self] note in
                MainActor.assumeIsolated {
                    guard let self else {
                        return
                    }
                    self.interruptions.append("\(note.name.rawValue) at \(Int(CACurrentMediaTime() - self.sceneClock)) s")
                }
            }
        }
    }

    private func deviceInfo() -> [String: Any] {
        let screen = UIScreen.main
        return [
            "model": Probe.model,
            "systemName": UIDevice.current.systemName,
            "systemVersion": UIDevice.current.systemVersion,
            "isSimulator": false,
            "maximumFramesPerSecond": screen.maximumFramesPerSecond,
            "physicalMemoryMB": Int(ProcessInfo.processInfo.physicalMemory / 1_048_576),
            "activeProcessorCount": ProcessInfo.processInfo.activeProcessorCount,
            "screenPoints": [Int(screen.bounds.width), Int(screen.bounds.height)],
            "screenScale": Int(screen.scale),
        ]
    }

    private func conditions() -> [String: Any] {
        let states = [UIDevice.BatteryState.unplugged: "unplugged", .charging: "charging", .full: "full"]
        return [
            "at": iso(Date()),
            "battery": Double(UIDevice.current.batteryLevel),
            "batteryState": states[UIDevice.current.batteryState] ?? "unknown",
            "brightness": Double(UIScreen.main.brightness),
            "lowPowerMode": ProcessInfo.processInfo.isLowPowerModeEnabled,
            "screenHeldOn": UIApplication.shared.isIdleTimerDisabled,
            "thermal": thermalName,
        ]
    }

    private var thermalName: String {
        ["nominal", "fair", "serious", "critical"][min(ProcessInfo.processInfo.thermalState.rawValue, 3)]
    }

    private func iso(_ date: Date) -> String {
        ISO8601DateFormatter().string(from: date)
    }

    private func switching() async {
        for cycle in 1...3 {
            for name in scenes {
                guard await load(name, prepare: { card(bindings: name); backend.play() }) else {
                    continue
                }
                await measure(name, "switch\(cycle)", 5)
            }
        }
    }

    private func look(_ name: String) async {
        guard await load(name, presentWait: 5, prepare: { session(bindings: name) }) else {
            return
        }
        try? await Task.sleep(for: .seconds(1))
        await advance(2)
        await still(name, "idle-2s")
        fire("start")
        await advance(1)
        await still(name, "start-1s")
        await advance(4)
        await still(name, "start-5s")
        set("work_elapsed", .number(0.5))
        await advance(1)
        await still(name, "work-50")
    }

    private func session(bindings name: String) {
        set("timer_mode", .text("interval"))
        set("cycles", .number(4))
        if name == "zen" { set("work_total", .number(1)) }
        set("work_elapsed", .number(0))
        set("work_rest", .bool(false))
        set("pause", .bool(false))
    }

    private func card(bindings name: String) {
        if name == "zen" {
            set("card", .bool(false))
        } else {
            set("timer_mode", .text("interval"))
            set("cycles", .number(1))
        }
        set("work_elapsed", .number(0))
    }

    private func load(
        _ name: String,
        cold: Bool = false,
        presentWait: CFTimeInterval = 60,
        prepare: () -> Void
    ) async -> Bool {
        let before = Probe.layerCount
        let begin = CACurrentMediaTime()
        do {
            try await backend.load(name)
        } catch {
            emit(["kind": "error", "scene": name, "message": "\(error)"])
            return false
        }
        let loaded = CACurrentMediaTime()
        prepare()
        surfaceID += 1
        var rendered: Present?
        while rendered == nil, CACurrentMediaTime() - loaded < 60 {
            try? await Task.sleep(for: .milliseconds(5))
            rendered = Probe.firstAcquire(after: before)
        }
        guard let rendered else {
            emit(["kind": "error", "scene": name, "message": "no frame rendered within 60 s"])
            return false
        }
        layer = rendered.layer
        var first: Present?
        while first == nil, CACurrentMediaTime() - rendered.time < presentWait {
            try? await Task.sleep(for: .milliseconds(5))
            first = Probe.firstPresent(after: before)
        }
        var fields: [String: Any] = [
            "kind": "load",
            "scene": name,
            "loadMs": ms(loaded - begin),
            "firstRenderMs": ms(rendered.time - begin),
            "memMB": round1(Probe.footprintMB()),
            "timing": Probe.timing,
        ]
        if let first {
            fields["firstFrameMs"] = ms(first.time - begin)
            if let last = Probe.lastPresent(upTo: before) { fields["swapGapMs"] = ms(first.time - last) }
            if cold { fields["launchToFirstFrameMs"] = ms(first.time - Probe.launch) }
        } else {
            emit(["kind": "error", "scene": name, "message": "rendered but not presented within \(Int(presentWait)) s"])
        }
        emit(fields)
        return true
    }

    private func measure(_ scene: String, _ label: String, _ seconds: Int, each: ((Double) -> Void)? = nil) async {
        _ = Probe.drain()
        let clock = ContinuousClock()
        let origin = clock.now
        let begin = Counters.now()
        let thermalStart = thermal
        var previous = begin
        var window = ProbeLog()
        var lastPresent: CFTimeInterval?
        var memSum = 0.0
        var memMax = 0.0
        let total = max(seconds, 1)
        for second in 1...total {
            each?(Double(second) / Double(total))
            try? await clock.sleep(until: origin + .seconds(second))
            let now = Counters.now()
            let log = Probe.drain()
            let times = presentTimes(log)
            var gaps = zip(times.dropFirst(), times).map { $0 - $1 }
            if let lastPresent, let first = times.first { gaps.append(first - lastPresent) }
            lastPresent = times.last ?? lastPresent
            let mem = Probe.footprintMB()
            memSum += mem
            memMax = max(memMax, mem)
            emit(now.rates(since: previous).merging([
                "kind": "sample",
                "scene": scene,
                "label": label,
                "t": second,
                "frames": times.count,
                "maxMs": ms(gaps.max() ?? 0),
                "gpuMs": ms(log.gpuSeconds),
                "mainLate": log.mainLate,
                "memMB": mem,
                "thermal": thermal,
            ]) { $1 })
            window.merge(log)
            previous = now
        }
        let elapsed = previous.time - begin.time
        let times = presentTimes(window)
        let gaps = zip(times.dropFirst(), times).map { ($0 - $1) * 1000 }.sorted()
        let target = 1000 / Double(backend.fps)
        var fields: [String: Any] = [
            "kind": "window",
            "scene": scene,
            "label": label,
            "seconds": round1(elapsed),
            "fps": round1(Double(times.count) / elapsed),
            "p50": round1(percentile(gaps, 0.5)),
            "p95": round1(percentile(gaps, 0.95)),
            "p99": round1(percentile(gaps, 0.99)),
            "maxMs": round1(gaps.last ?? 0),
            "hitches": gaps.filter { $0 > target * 1.5 }.count,
            "gaps50": gaps.filter { $0 > 50 }.count,
            "unpresented": window.unpresented,
            "rendered": round1(Double(window.acquires.filter { $0.layer == layer }.count) / elapsed),
            "gpuMsPerSec": round1(window.gpuSeconds * 1000 / elapsed),
            "gpuMsPerFrame": round2(window.gpuSeconds * 1000 / Double(max(times.count, 1))),
            "mainLate": window.mainLate,
            "mainMaxMs": ms(window.mainMaxGap),
            "memMB": round1(memSum / Double(total)),
            "memMaxMB": round1(memMax),
            "thermalStart": thermalStart,
            "thermalEnd": thermal,
            "battery": battery,
        ]
        if let first = times.first { fields["firstPresentMs"] = ms(first - begin.time) }
        emit(previous.rates(since: begin).merging(fields) { $1 })
    }

    private func advance(_ seconds: Double) async {
        let steps = Int((seconds * 60).rounded())
        for step in 1...steps {
            if step == steps {
                try? await Task.sleep(for: .milliseconds(200))
                lastStepStarted = CACurrentMediaTime()
            }
            await backend.step(1.0 / 60)
        }
        try? await Task.sleep(for: .seconds(1))
    }

    private func still(_ scene: String, _ name: String) async {
        guard Probe.timing == "presented", Probe.hasPresented(layer: layer, acquiredAfter: lastStepStarted) else {
            emit(["kind": "error", "scene": scene, "message": "no confirmed display after final step: \(name)"])
            return
        }
        emit(["kind": "still", "scene": scene, "shot": "\(scene)-\(name)"])
        try? await Task.sleep(for: .seconds(stillSeconds))
    }

    private func coolDown() async {
        var waited = 0
        while ProcessInfo.processInfo.thermalState != .nominal, waited < thermalWait {
            if waited == 0 { emit(["kind": "cooling", "thermal": thermal]) }
            try? await Task.sleep(for: .seconds(5))
            waited += 5
        }
    }

    private func set(_ name: String, _ value: BenchValue) {
        do {
            try backend.set(name, value)
        } catch {
            emit(["kind": "error", "message": "set \(name): \(error)"])
        }
    }

    private func fire(_ name: String) {
        do {
            try backend.fire(name)
        } catch {
            emit(["kind": "error", "message": "fire \(name): \(error)"])
        }
    }

    private func presentTimes(_ log: ProbeLog) -> [CFTimeInterval] {
        log.presents.filter { $0.layer == layer }.map(\.time).sorted()
    }

    private var thermal: Int { ProcessInfo.processInfo.thermalState.rawValue }

    private func emit(_ fields: [String: Any]) {
        var line = fields
        line["lib"] = backend.library
        line["scenario"] = scenario
        line["targetFps"] = backend.fps
        line["at"] = round1(CACurrentMediaTime() - Probe.launch)
        if let runIndex { line["run"] = runIndex }
        let scale = (fields["kind"] as? String)?.hasPrefix("heat") == true ? 1000.0 : 100.0
        line = line.mapValues { value in
            (value as? Double).flatMap { $0.isFinite ? Decimal(string: String(($0 * scale).rounded() / scale)) : nil } ?? value
        }
        guard let data = try? JSONSerialization.data(withJSONObject: line, options: [.sortedKeys]) else {
            return
        }
        print(String(decoding: data, as: UTF8.self))
    }

    private func percentile(_ sorted: [Double], _ fraction: Double) -> Double {
        sorted.isEmpty ? 0 : sorted[min(sorted.count - 1, Int((Double(sorted.count - 1) * fraction).rounded()))]
    }

    private func ms(_ seconds: Double) -> Double { round1(seconds * 1000) }

    private func round1(_ value: Double) -> Double { value.isFinite ? (value * 10).rounded() / 10 : 0 }

    private func round2(_ value: Double) -> Double { value.isFinite ? (value * 100).rounded() / 100 : 0 }

    private var battery: Int { Int((UIDevice.current.batteryLevel * 100).rounded()) }
}
