import Foundation

internal final class RenderLane: Thread {
    internal static let shared: RenderLane = {
        let lane: RenderLane = .init()
        lane.name = "scenekit-render"
        lane.qualityOfService = .userInteractive
        lane.start()
        lane.ready.wait()
        return lane
    }()

    private let ready: DispatchSemaphore = .init(value: 0)
    private var runLoop: CFRunLoop?

    override internal func main() {
        runLoop = CFRunLoopGetCurrent()
        RunLoop.current.add(NSMachPort(), forMode: .default)
        ready.signal()
        while true {
            autoreleasepool { _ = RunLoop.current.run(mode: .default, before: .distantFuture) }
        }
    }

    internal func post(_ block: @escaping () -> Void) {
        CFRunLoopPerformBlock(runLoop, CFRunLoopMode.commonModes.rawValue) { autoreleasepool(invoking: block) }
        CFRunLoopWakeUp(runLoop)
    }

    internal func run<T>(_ block: @escaping () -> T) async -> T {
        await withCheckedContinuation { continuation in
            post { continuation.resume(returning: block()) }
        }
    }

    deinit {}
}
