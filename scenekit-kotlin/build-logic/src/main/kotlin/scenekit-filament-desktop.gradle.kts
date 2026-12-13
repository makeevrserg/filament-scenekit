plugins {
    `java-library`
    `maven-publish`
}

pluginManager.apply("ru.astrainteractive.gradleplugin.java.version")
pluginManager.apply("ru.astrainteractive.gradleplugin.java.utf8")
pluginManager.apply("ru.astrainteractive.gradleplugin.publication")
