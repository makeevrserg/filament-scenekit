import Darwin
import Foundation
import Metal
import ObjectiveC
import QuartzCore
import UIKit

struct Present {
    let layer: Int
    let time: CFTimeInterval
    var acquiredAt: CFTimeInterval = 0
}

struct ProbeLog {
    var presents: [Present] = []
    var acquires: [Present] = []
    var unpresented: Int = 0
    var gpuSeconds: Double = 0
    var mainLate: Int = 0
    var mainMaxGap: Double = 0

    mutating func merge(_ other: ProbeLog) {
        presents += other.presents
        acquires += other.acquires
        unpresented += other.unpresented
        gpuSeconds += other.gpuSeconds
        mainLate += other.mainLate
        mainMaxGap = max(mainMaxGap, other.mainMaxGap)
    }
}

struct Power {
    var interruptWakeups: UInt64 = 0
    var idleWakeups: UInt64 = 0
    var gpuNs: UInt64 = 0
    var energyNj: UInt64 = 0
}

struct Counters {
    let time: CFTimeInterval
    let cpu: Double
    let mainCpu: Double
    let power: Power

    static func now() -> Counters {
        Counters(time: CACurrentMediaTime(), cpu: Probe.processCpu(), mainCpu: Probe.mainCpu(), power: Probe.power())
    }

    func rates(since start: Counters) -> [String: Any] {
        let wall = max(time - start.time, 0.001)
        func perSecond(_ now: UInt64, _ then: UInt64) -> Double {
            now >= then ? Double(now - then) / wall : 0
        }
        return [
            "cpuPct": (cpu - start.cpu) / wall * 100,
            "mainCpuPct": (mainCpu - start.mainCpu) / wall * 100,
            "wakeups": perSecond(power.interruptWakeups, start.power.interruptWakeups),
            "idleWakeups": perSecond(power.idleWakeups, start.power.idleWakeups),
            "kernelGpuMsPerSec": perSecond(power.gpuNs, start.power.gpuNs) / 1_000_000,
            "energyMw": perSecond(power.energyNj, start.power.energyNj) / 1_000_000,
        ]
    }
}

enum Probe {
    private static let lock = NSLock()
    nonisolated(unsafe) private static var state = ProbeLog()
    nonisolated(unsafe) private static var layers = 0
    nonisolated(unsafe) private static var layerKey: UInt8 = 0
    nonisolated(unsafe) private static var mainThread: thread_act_t = 0
    nonisolated(unsafe) private(set) static var launch: CFTimeInterval = 0
    nonisolated(unsafe) static var timing = "none"

    @MainActor
    static func install() {
        mainThread = mach_thread_self()
        launch = launchTime()
        if let original = class_getInstanceMethod(CAMetalLayer.self, #selector(CAMetalLayer.nextDrawable)),
           let probe = class_getInstanceMethod(CAMetalLayer.self, #selector(CAMetalLayer.benchNextDrawable)) {
            method_exchangeImplementations(original, probe)
        }
        hookCommit()
        MainPulse().start()
    }

    static var layerCount: Int { lock.withLock { layers } }

    static var model: String {
        var system = utsname()
        uname(&system)
        return withUnsafeBytes(of: system.machine) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
    }

    static func tag(_ layer: CAMetalLayer) -> Int {
        if let tag = objc_getAssociatedObject(layer, &layerKey) as? Int {
            return tag
        }
        let tag = lock.withLock {
            layers += 1
            return layers
        }
        objc_setAssociatedObject(layer, &layerKey, tag, .OBJC_ASSOCIATION_RETAIN_NONATOMIC)
        return tag
    }

    static func presented(layer: Int, time: CFTimeInterval, acquiredAt: CFTimeInterval) {
        lock.withLock {
            if time > 0 {
                state.presents.append(Present(layer: layer, time: time, acquiredAt: acquiredAt))
            } else {
                state.unpresented += 1
            }
        }
    }

    static func gpu(_ seconds: Double) {
        lock.withLock { state.gpuSeconds += max(seconds, 0) }
    }

    static func mainGap(_ gap: Double, late: Bool) {
        lock.withLock {
            state.mainMaxGap = max(state.mainMaxGap, gap)
            if late { state.mainLate += 1 }
        }
    }

    static func drain() -> ProbeLog {
        lock.withLock {
            let log = state
            state = ProbeLog()
            return log
        }
    }

    static func hasPresented(layer: Int, acquiredAfter: CFTimeInterval) -> Bool {
        lock.withLock { state.presents.contains { $0.layer == layer && $0.acquiredAt >= acquiredAfter } }
    }

    static func acquired(layer: Int) {
        let time = CACurrentMediaTime()
        lock.withLock { state.acquires.append(Present(layer: layer, time: time)) }
    }

    static func firstAcquire(after layer: Int) -> Present? {
        lock.withLock { state.acquires.filter { $0.layer > layer }.min { $0.time < $1.time } }
    }

    static func firstPresent(after layer: Int) -> Present? {
        lock.withLock { state.presents.filter { $0.layer > layer }.min { $0.time < $1.time } }
    }

    static func lastPresent(upTo layer: Int) -> CFTimeInterval? {
        lock.withLock { state.presents.filter { $0.layer <= layer }.map(\.time).max() }
    }

    static func processCpu() -> Double {
        var usage = rusage()
        getrusage(RUSAGE_SELF, &usage)
        return seconds(usage.ru_utime) + seconds(usage.ru_stime)
    }

    static func mainCpu() -> Double {
        var info = thread_basic_info()
        var count = mach_msg_type_number_t(MemoryLayout<thread_basic_info>.size / MemoryLayout<integer_t>.size)
        let status = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
                thread_info(mainThread, thread_flavor_t(THREAD_BASIC_INFO), $0, &count)
            }
        }
        guard status == KERN_SUCCESS else {
            return 0
        }
        return seconds(info.user_time) + seconds(info.system_time)
    }

    static func power() -> Power {
        var info = task_power_info_v2()
        var count = mach_msg_type_number_t(MemoryLayout<task_power_info_v2>.size / MemoryLayout<natural_t>.size)
        let status = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
                task_info(mach_task_self_, task_flavor_t(TASK_POWER_INFO_V2), $0, &count)
            }
        }
        guard status == KERN_SUCCESS else {
            return Power()
        }
        return Power(
            interruptWakeups: info.cpu_energy.task_interrupt_wakeups,
            idleWakeups: info.cpu_energy.task_platform_idle_wakeups,
            gpuNs: info.gpu_energy.task_gpu_utilisation,
            energyNj: info.task_energy
        )
    }

    static func footprintMB() -> Double {
        var info = task_vm_info_data_t()
        var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<integer_t>.size)
        let status = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
                task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
            }
        }
        return status == KERN_SUCCESS ? Double(info.phys_footprint) / 1_048_576 : 0
    }

    private static func hookCommit() {
        guard let queue = MTLCreateSystemDefaultDevice()?.makeCommandQueue() else {
            return
        }
        let selector = #selector(MTLCommandBuffer.commit)
        let buffers = [queue.makeCommandBuffer(), queue.makeCommandBufferWithUnretainedReferences()].compactMap { $0 }
        var hooked = Set<OpaquePointer>()
        for buffer in buffers {
            guard let type = object_getClass(buffer),
                  let method = class_getInstanceMethod(type, selector),
                  hooked.insert(method).inserted
            else {
                continue
            }
            typealias Commit = @convention(c) (AnyObject, Selector) -> Void
            let original = unsafeBitCast(method_getImplementation(method), to: Commit.self)
            let replacement: @convention(block) (AnyObject) -> Void = { object in
                (object as? MTLCommandBuffer)?.addCompletedHandler { done in
                    Probe.gpu(done.gpuEndTime - done.gpuStartTime)
                }
                original(object, selector)
            }
            method_setImplementation(method, imp_implementationWithBlock(replacement))
        }
    }

    private static func launchTime() -> CFTimeInterval {
        var info = kinfo_proc()
        var size = MemoryLayout<kinfo_proc>.stride
        var mib: [Int32] = [CTL_KERN, KERN_PROC, KERN_PROC_PID, getpid()]
        guard sysctl(&mib, u_int(mib.count), &info, &size, nil, 0) == 0 else {
            return CACurrentMediaTime()
        }
        let start = info.kp_proc.p_un.__p_starttime
        let wall = Double(start.tv_sec) + Double(start.tv_usec) / 1_000_000
        return CACurrentMediaTime() - (Date().timeIntervalSince1970 - wall)
    }

    private static func seconds(_ time: timeval) -> Double {
        Double(time.tv_sec) + Double(time.tv_usec) / 1_000_000
    }

    private static func seconds(_ time: time_value_t) -> Double {
        Double(time.seconds) + Double(time.microseconds) / 1_000_000
    }
}

@objc private protocol PresentFeedback {
    var presentedTime: CFTimeInterval { get }
    func addPresentedHandler(_ handler: @escaping (AnyObject) -> Void)
}

extension CAMetalLayer {
    @objc dynamic func benchNextDrawable() -> CAMetalDrawable? {
        guard let drawable = benchNextDrawable() else {
            return nil
        }
        let layer = Probe.tag(self)
        let acquiredAt = CACurrentMediaTime()
        Probe.acquired(layer: layer)
        let object = drawable as AnyObject
        if object.responds(to: #selector(PresentFeedback.addPresentedHandler(_:))) {
            Probe.timing = "presented"
            unsafeBitCast(object, to: PresentFeedback.self).addPresentedHandler { presented in
                Probe.presented(layer: layer, time: unsafeBitCast(presented, to: PresentFeedback.self).presentedTime, acquiredAt: acquiredAt)
            }
        } else {
            Probe.timing = "acquired"
            Probe.presented(layer: layer, time: CACurrentMediaTime(), acquiredAt: acquiredAt)
        }
        return drawable
    }
}

final class MainPulse: NSObject {
    private var last: CFTimeInterval = 0

    func start() {
        CADisplayLink(target: self, selector: #selector(tick)).add(to: .main, forMode: .common)
    }

    @objc private func tick(_ link: CADisplayLink) {
        if last > 0 {
            let gap = link.timestamp - last
            Probe.mainGap(gap, late: gap > link.duration * 1.5)
        }
        last = link.timestamp
    }
}
