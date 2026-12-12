import SwiftUI

@main
struct BenchApp: App {
    @State private var runner = BenchRunner(backend: makeBackend())

    var body: some Scene {
        WindowGroup {
            ZStack {
                Color.black
                runner.backend.surface()
                    .id(runner.surfaceID)
            }
            .ignoresSafeArea()
            .statusBarHidden()
            .persistentSystemOverlays(.hidden)
            .task { await runner.start() }
        }
    }
}
