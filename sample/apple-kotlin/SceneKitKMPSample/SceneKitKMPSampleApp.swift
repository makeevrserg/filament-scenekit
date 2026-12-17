import SceneKitKMP
import SwiftUI

@main
internal struct SceneKitKMPSampleApp: App {
    private let module: SceneKitUiModule = .init(sceneKitModule: Scenekit_coreSceneKitModule())

    internal var body: some Scene {
        WindowGroup {
            ContentView(module: module)
        }
    }
}
