import org.jetbrains.kotlin.gradle.ExperimentalKotlinGradlePluginApi
import org.jetbrains.kotlin.gradle.dsl.KotlinMultiplatformExtension

pluginManager.withPlugin("org.jetbrains.kotlin.multiplatform") {
    pluginManager.apply("ru.astrainteractive.gradleplugin.android.sdk")
    pluginManager.apply("ru.astrainteractive.gradleplugin.android.namespace")
    pluginManager.apply("ru.astrainteractive.gradleplugin.android.java")
    pluginManager.apply("ru.astrainteractive.gradleplugin.publication")

    extensions.configure<KotlinMultiplatformExtension> {
        jvm()

        @OptIn(ExperimentalKotlinGradlePluginApi::class)
        applyDefaultHierarchyTemplate {
            common {
                group("filamentJvm") {
                    withAndroidTarget()
                    withJvm()
                }
            }
        }

        pluginManager.withPlugin("com.android.kotlin.multiplatform.library") {
            sourceSets.named("androidMain").configure {
                dependsOn(sourceSets.getByName("filamentJvmMain"))
            }
        }
    }
}
