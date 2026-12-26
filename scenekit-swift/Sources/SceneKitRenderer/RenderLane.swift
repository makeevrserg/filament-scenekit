import Foundation

package final class RenderLane: Thread {
    package static let shared: RenderLane = {
        let lane: RenderLane = .init()
        lane.name = "scenekit-render"
        lane.qualityOfService = .userInteractive
        lane.start()
        lane.ready.wait()
        return lane
    }()

    private let ready: DispatchSemaphore = .init(value: 0)
    private var runLoop: CFRunLoop?

    override package func main() {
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

    package func runAndWait(_ block: @escaping () -> Void) {
        let done: DispatchSemaphore = .init(value: 0)
        post {
            block()
            done.signal()
        }
        done.wait()
    }

    internal func run<T>(_ block: @escaping () -> T) async -> T {
        await withCheckedContinuation { continuation in
            post { continuation.resume(returning: block()) }
        }
    }

    deinit {}
}
