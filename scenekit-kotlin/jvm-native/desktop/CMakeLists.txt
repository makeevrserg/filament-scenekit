cmake_minimum_required(VERSION 3.22)
project(filament-desktop-jni C CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_C_STANDARD 11)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

if (MSVC)
    set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>")
    add_compile_options($<$<COMPILE_LANGUAGE:CXX>:/FIcstring>)
elseif (FILAMENT_PLATFORM STREQUAL "linux")
    add_compile_options(-stdlib=libc++ -ffunction-sections -fdata-sections)
    add_link_options(-stdlib=libc++)
endif()

if (APPLE)
    set(JNI_OS_DIR darwin)
elseif (WIN32)
    set(JNI_OS_DIR win32)
else()
    set(JNI_OS_DIR linux)
endif()

set(UPSTREAM_CPP_DIR "${FILAMENT_SRC_DIR}/android/filament-android/src/main/cpp")
set(UPSTREAM_COMMON_DIR "${FILAMENT_SRC_DIR}/android/common")

set(FILAMENT_JNI_SOURCES
    "${UPSTREAM_CPP_DIR}/ACESLegacyToneMapper.cpp"
    "${UPSTREAM_CPP_DIR}/ACESToneMapper.cpp"
    "${UPSTREAM_CPP_DIR}/AgxToneMapper.cpp"
    "${UPSTREAM_CPP_DIR}/BlobCache.cpp"
    "${UPSTREAM_CPP_DIR}/Box.cpp"
    "${UPSTREAM_CPP_DIR}/BufferObject.cpp"
    "${UPSTREAM_CPP_DIR}/Camera.cpp"
    "${UPSTREAM_CPP_DIR}/Colors.cpp"
    "${UPSTREAM_CPP_DIR}/ColorGrading.cpp"
    "${UPSTREAM_CPP_DIR}/DisplayRangeToneMapper.cpp"
    "${UPSTREAM_CPP_DIR}/Engine.cpp"
    "${UPSTREAM_CPP_DIR}/EntityManager.cpp"
    "${UPSTREAM_CPP_DIR}/Exposure.cpp"
    "${UPSTREAM_CPP_DIR}/Fence.cpp"
    "${UPSTREAM_CPP_DIR}/FilmicToneMapper.cpp"
    "${UPSTREAM_CPP_DIR}/FramePacer.cpp"
    "${UPSTREAM_CPP_DIR}/Frustum.cpp"
    "${UPSTREAM_CPP_DIR}/GT7ToneMapper.cpp"
    "${UPSTREAM_CPP_DIR}/GenericToneMapper.cpp"
    "${UPSTREAM_CPP_DIR}/IndexBuffer.cpp"
    "${UPSTREAM_CPP_DIR}/IndirectLight.cpp"
    "${UPSTREAM_CPP_DIR}/InstanceBuffer.cpp"
    "${UPSTREAM_CPP_DIR}/LightManager.cpp"
    "${UPSTREAM_CPP_DIR}/LinearToneMapper.cpp"
    "${UPSTREAM_CPP_DIR}/Material.cpp"
    "${UPSTREAM_CPP_DIR}/MaterialInstance.cpp"
    "${UPSTREAM_CPP_DIR}/MathUtils.cpp"
    "${UPSTREAM_CPP_DIR}/MorphTargetBuffer.cpp"
    "${UPSTREAM_CPP_DIR}/PBRNeutralToneMapper.cpp"
    "${UPSTREAM_CPP_DIR}/PixelBufferDescriptor.cpp"
    "${UPSTREAM_CPP_DIR}/RenderableManager.cpp"
    "${UPSTREAM_CPP_DIR}/Renderer.cpp"
    "${UPSTREAM_CPP_DIR}/RenderTarget.cpp"
    "${UPSTREAM_CPP_DIR}/Scene.cpp"
    "${UPSTREAM_CPP_DIR}/Skybox.cpp"
    "${UPSTREAM_CPP_DIR}/SkinningBuffer.cpp"
    "${UPSTREAM_CPP_DIR}/Stream.cpp"
    "${UPSTREAM_CPP_DIR}/SurfaceOrientation.cpp"
    "${UPSTREAM_CPP_DIR}/SwapChain.cpp"
    "${UPSTREAM_CPP_DIR}/Texture.cpp"
    "${UPSTREAM_CPP_DIR}/TextureSampler.cpp"
    "${UPSTREAM_CPP_DIR}/ToneMapper.cpp"
    "${UPSTREAM_CPP_DIR}/TransformManager.cpp"
    "${UPSTREAM_CPP_DIR}/VertexBuffer.cpp"
    "${UPSTREAM_CPP_DIR}/View.cpp"
    "${UPSTREAM_CPP_DIR}/Viewport.cpp"
    "${UPSTREAM_COMMON_DIR}/CallbackUtils.cpp"
    "${UPSTREAM_COMMON_DIR}/NioUtils.cpp"
    "${UPSTREAM_COMMON_DIR}/JniUtils.cpp"
    "${FILAMENT_SRC_DIR}/filament/backend/src/VirtualMachineEnv.cpp"
    src/main/cpp/DesktopNativeWindow.cpp
    src/main/cpp/DesktopFilamentJni.cpp
)

add_library(filament-desktop-jni SHARED ${FILAMENT_JNI_SOURCES})

set_target_properties(filament-desktop-jni PROPERTIES
    OUTPUT_NAME filament-desktop-jni
    LIBRARY_OUTPUT_DIRECTORY "$<1:${FILA_OUTPUT_DIR}>"
    RUNTIME_OUTPUT_DIRECTORY "$<1:${FILA_OUTPUT_DIR}>"
)

target_compile_definitions(filament-desktop-jni PRIVATE FILAMENT_SUPPORTS_VULKAN=1)

target_include_directories(filament-desktop-jni PRIVATE
    "${FILAMENT_SRC_DIR}/android"
    "${FILAMENT_INCLUDE_DIR}"
    "${FILAMENT_SRC_DIR}/filament/backend/include"
    "${FILAMENT_SRC_DIR}/third_party/robin-map"
    "${FILAMENT_SRC_DIR}/third_party/perfetto"
    "${FILAMENT_SRC_DIR}/libs/bluevk/include"
    "${FILAMENT_SRC_DIR}/libs/utils/include"
    "${JNI_HOME}/include"
    "${JNI_HOME}/include/${JNI_OS_DIR}"
)

function(add_filament_static_lib name required)
    set(path "${FILAMENT_LIB_DIR}/${CMAKE_STATIC_LIBRARY_PREFIX}${name}${CMAKE_STATIC_LIBRARY_SUFFIX}")
    if (EXISTS "${path}")
        add_library("filament_prebuilt_${name}" STATIC IMPORTED)
        set_target_properties("filament_prebuilt_${name}" PROPERTIES IMPORTED_LOCATION "${path}")
        target_link_libraries(filament-desktop-jni PRIVATE "filament_prebuilt_${name}")
    elseif (required)
        message(FATAL_ERROR "Missing required Filament static library: ${path}")
    endif()
endfunction()

set(REQUIRED_FILAMENT_LIBS
    filament-generatePrefilterMipmap
    filament
    backend
    filaflat
    filabridge
    ibl-lite
    geometry
    ktxreader
    bluegl
    bluevk
    smol-v
    zstd
    utils
)

set(OPTIONAL_FILAMENT_LIBS
    image
    basis_transcoder
    abseil
    perfetto
    webgpu_dawn
)

if (FILAMENT_PLATFORM STREQUAL "linux")
    target_link_options(filament-desktop-jni PRIVATE "LINKER:--start-group")
endif()

foreach(lib IN LISTS REQUIRED_FILAMENT_LIBS)
    add_filament_static_lib(${lib} TRUE)
endforeach()

foreach(lib IN LISTS OPTIONAL_FILAMENT_LIBS)
    add_filament_static_lib(${lib} FALSE)
endforeach()

set(SEAL_SCRIPT "${CMAKE_CURRENT_SOURCE_DIR}/src/main/cpp/filament-desktop-jni.map")

if (APPLE)
    target_link_libraries(filament-desktop-jni PRIVATE
        "-framework Cocoa"
        "-framework Metal"
        "-framework QuartzCore"
        "-framework CoreVideo"
        "-framework OpenGL"
    )
    target_link_options(filament-desktop-jni PRIVATE
        "LINKER:-exported_symbol,_Java_*"
        "LINKER:-exported_symbol,_JNI_OnLoad"
        "LINKER:-dead_strip"
    )
elseif (WIN32)
    target_link_libraries(filament-desktop-jni PRIVATE opengl32 gdi32 user32 shlwapi)
else()
    target_link_libraries(filament-desktop-jni PRIVATE GL ${CMAKE_DL_LIBS} "-Wl,--end-group")
    target_link_options(filament-desktop-jni PRIVATE
        -static-libstdc++
        "LINKER:--version-script=${SEAL_SCRIPT}"
        "LINKER:--gc-sections"
        "LINKER:-z,noexecstack"
    )
    set_target_properties(filament-desktop-jni PROPERTIES LINK_DEPENDS "${SEAL_SCRIPT}")
endif()

if (CMAKE_BUILD_TYPE STREQUAL "Release" AND NOT WIN32)
    if (APPLE)
        set(STRIP_ARGS -x)
    else()
        set(STRIP_ARGS --strip-unneeded)
    endif()
    add_custom_command(TARGET filament-desktop-jni POST_BUILD
        COMMAND strip ${STRIP_ARGS} "$<TARGET_FILE:filament-desktop-jni>"
    )
endif()
