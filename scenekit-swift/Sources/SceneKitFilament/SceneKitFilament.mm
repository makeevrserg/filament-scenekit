#include "SceneKitFilament.h"

#include <cmath>
#include <cstdlib>
#include <cstring>

#include <filament/Camera.h>
#include <filament/ColorGrading.h>
#include <filament/Engine.h>
#include <filament/IndexBuffer.h>
#include <filament/IndirectLight.h>
#include <filament/LightManager.h>
#include <filament/Material.h>
#include <filament/MaterialChunkType.h>
#include <filament/MaterialEnums.h>
#include <filament/MaterialInstance.h>
#include <filament/RenderTarget.h>
#include <filament/RenderableManager.h>
#include <filament/Renderer.h>
#include <filament/Scene.h>
#include <filament/Skybox.h>
#include <filament/SwapChain.h>
#include <filament/Texture.h>
#include <filament/TextureSampler.h>
#include <filament/ToneMapper.h>
#include <filament/TransformManager.h>
#include <filament/VertexBuffer.h>
#include <filament/View.h>
#include <filament/Viewport.h>
#include <geometry/SurfaceOrientation.h>
#include <image/Ktx1Bundle.h>
#include <ktxreader/Ktx1Reader.h>
#include <utils/EntityManager.h>

#include <algorithm>
#include <vector>

using namespace filament;
using namespace filament::math;
using utils::Entity;
using utils::EntityManager;

struct SKFMotionPass {
    Scene *scene;
    View *view;
    Camera *camera;
    Entity cameraEntity;
    Entity renderable;
    VertexBuffer *vertices;
    IndexBuffer *indices;
    MaterialInstance *instance;
    Texture *output;
    RenderTarget *target;
    bool enabled = true;
};

struct SKFStage {
    std::vector<SKFMotionPass *> motionPasses;
    Engine *engine;
    Renderer *renderer;
    Scene *scene;
    View *view;
    Camera *camera;
    Entity cameraEntity;
    ColorGrading *colorGrading = nullptr;
    IndirectLight *indirectLight = nullptr;
    Texture *reflections = nullptr;
    Skybox *skybox = nullptr;
    Texture *skyboxTexture = nullptr;
};

struct SKFRenderableBuilder {
    RenderableManager::Builder builder;
    explicit SKFRenderableBuilder(size_t count) : builder(count) {}
};

static Engine *E(SKFEngine *engine) { return reinterpret_cast<Engine *>(engine); }
static Material *M(SKFMaterial *material) { return reinterpret_cast<Material *>(material); }
static MaterialInstance *MI(SKFMaterialInstance *instance) { return reinterpret_cast<MaterialInstance *>(instance); }
static VertexBuffer *VB(SKFVertexBuffer *buffer) { return reinterpret_cast<VertexBuffer *>(buffer); }
static IndexBuffer *IB(SKFIndexBuffer *buffer) { return reinterpret_cast<IndexBuffer *>(buffer); }
static Texture *T(SKFTexture *texture) { return reinterpret_cast<Texture *>(texture); }
static Entity entityOf(uint32_t id) { return Entity::import(int(id)); }

static void freeBuffer(void *buffer, size_t, void *) { std::free(buffer); }

static void *copyBytes(const void *bytes, size_t length) {
    void *copy = std::malloc(length == 0 ? 1 : length);
    if (length > 0) std::memcpy(copy, bytes, length);
    return copy;
}

static View::QualityLevel quality(int32_t level) {
    switch (level) {
        case 0: return View::QualityLevel::LOW;
        case 2: return View::QualityLevel::HIGH;
        case 3: return View::QualityLevel::ULTRA;
        default: return View::QualityLevel::MEDIUM;
    }
}

template <typename V> static void setFloat(V &target, float value) { if (!std::isnan(value)) target = value; }
template <typename V> static void setInt(V &target, int32_t value) { if (value != INT32_MIN) target = V(value); }
static void setBool(bool &target, int8_t value) { if (value >= 0) target = value != 0; }

extern "C" {

SKFEngine *skf_engine_create(void) {
    Engine::Config config;
    config.enableMultipleDirectionalLights = true;
    Engine *engine = Engine::Builder()
        .backend(Engine::Backend::METAL)
        .config(&config)
        .feature("engine.color_grading.use_1d_lut", true)
        .build();
    return reinterpret_cast<SKFEngine *>(engine);
}

void skf_engine_destroy(SKFEngine *engine) {
    Engine *e = E(engine);
    Engine::destroy(&e);
}

void skf_engine_flush(SKFEngine *engine) { E(engine)->flush(); }

void skf_engine_flush_and_wait(SKFEngine *engine) { E(engine)->flushAndWait(); }

bool skf_engine_astc_supported(SKFEngine *engine) {
    return Texture::isTextureFormatSupported(*E(engine), Texture::InternalFormat::RGBA_ASTC_4x4) &&
           Texture::isTextureFormatSupported(*E(engine), Texture::InternalFormat::SRGB8_ALPHA8_ASTC_4x4);
}

uint32_t skf_engine_max_texture_size(SKFEngine *engine) {
    return uint32_t(Texture::getMaxTextureSize(*E(engine), Texture::Sampler::SAMPLER_2D));
}

SKFSwapChain *skf_swapchain_create(SKFEngine *engine, void *metalLayer) {
    return reinterpret_cast<SKFSwapChain *>(E(engine)->createSwapChain(metalLayer));
}

void skf_swapchain_destroy(SKFEngine *engine, SKFSwapChain *swapChain) {
    E(engine)->destroy(reinterpret_cast<SwapChain *>(swapChain));
}

uint32_t skf_entity_create(SKFEngine *engine, bool withTransform) {
    Entity entity = EntityManager::get().create();
    if (withTransform) E(engine)->getTransformManager().create(entity);
    return uint32_t(entity.getId());
}

void skf_entity_destroy(SKFEngine *engine, uint32_t entity) {
    Entity e = entityOf(entity);
    E(engine)->destroy(e);
    E(engine)->getTransformManager().destroy(e);
    EntityManager::get().destroy(e);
}

void skf_transform_set(SKFEngine *engine, uint32_t entity, const float *matrix) {
    auto &tm = E(engine)->getTransformManager();
    auto instance = tm.getInstance(entityOf(entity));
    if (!instance) return;
    mat4f value;
    std::memcpy(&value, matrix, sizeof(float) * 16);
    tm.setTransform(instance, value);
}

SKFStage *skf_stage_create(SKFEngine *engine) {
    auto *stage = new SKFStage();
    Engine *e = E(engine);
    stage->engine = e;
    stage->renderer = e->createRenderer();
    stage->scene = e->createScene();
    stage->cameraEntity = EntityManager::get().create();
    stage->camera = e->createCamera(stage->cameraEntity);
    stage->view = e->createView();
    stage->view->setScene(stage->scene);
    stage->view->setCamera(stage->camera);
    stage->view->setPostProcessingEnabled(true);
    stage->view->setScreenSpaceRefractionEnabled(true);
    skf_stage_set_clear_color(stage, 0, 0, 0, 1);
    return stage;
}

void skf_stage_destroy(SKFStage *stage) {
    Engine *e = stage->engine;
    stage->scene->setIndirectLight(nullptr);
    stage->scene->setSkybox(nullptr);
    stage->view->setColorGrading(nullptr);
    if (stage->indirectLight) e->destroy(stage->indirectLight);
    if (stage->reflections) e->destroy(stage->reflections);
    if (stage->skybox) e->destroy(stage->skybox);
    if (stage->skyboxTexture) e->destroy(stage->skyboxTexture);
    if (stage->colorGrading) e->destroy(stage->colorGrading);
    e->destroy(stage->renderer);
    e->destroy(stage->view);
    e->destroy(stage->scene);
    e->destroyCameraComponent(stage->cameraEntity);
    EntityManager::get().destroy(stage->cameraEntity);
    delete stage;
}

void skf_stage_set_clear_color(SKFStage *stage, float r, float g, float b, float a) {
    Renderer::ClearOptions options;
    options.clearColor = {r, g, b, a};
    options.clear = true;
    stage->renderer->setClearOptions(options);
}

void skf_stage_set_viewport(SKFStage *stage, uint32_t width, uint32_t height) {
    stage->view->setViewport({0, 0, width, height});
}

void skf_stage_set_frustum(SKFStage *stage, double left, double right, double bottom, double top, double near, double far) {
    stage->camera->setProjection(Camera::Projection::PERSPECTIVE, left, right, bottom, top, near, far);
}

void skf_stage_set_vertical_fov(SKFStage *stage, double degrees, double aspect, double near, double far) {
    stage->camera->setProjection(degrees, aspect, near, far, Camera::Fov::VERTICAL);
}

void skf_stage_set_projection(SKFStage *stage, const double *matrix, double near, double far) {
    mat4 value;
    std::memcpy(&value, matrix, sizeof(double) * 16);
    stage->camera->setCustomProjection(value, near, far);
}

void skf_stage_set_camera_model(SKFStage *stage, const float *matrix) {
    mat4f value;
    std::memcpy(&value, matrix, sizeof(float) * 16);
    stage->camera->setModelMatrix(value);
}

void skf_stage_set_exposure(SKFStage *stage, float aperture, float shutter, float iso) {
    stage->camera->setExposure(aperture, shutter, iso);
}

void skf_stage_add(SKFStage *stage, uint32_t entity) { stage->scene->addEntity(entityOf(entity)); }

void skf_stage_remove(SKFStage *stage, uint32_t entity) { stage->scene->remove(entityOf(entity)); }

size_t skf_stage_renderable_count(SKFStage *stage) { return stage->scene->getRenderableCount(); }

static void renderMotionPasses(SKFStage *stage) {
    for (SKFMotionPass *pass : stage->motionPasses) {
        if (pass->enabled) stage->renderer->render(pass->view);
    }
}

bool skf_stage_render(SKFStage *stage, SKFSwapChain *swapChain, uint64_t vsyncNanos) {
    if (!stage->renderer->beginFrame(reinterpret_cast<SwapChain *>(swapChain), vsyncNanos)) return false;
    renderMotionPasses(stage);
    stage->renderer->render(stage->view);
    stage->renderer->endFrame();
    return true;
}

static constexpr int captureFrames = 2;

bool skf_stage_capture(SKFStage *stage, uint32_t width, uint32_t height, uint8_t *out) {
    Engine *e = stage->engine;
    SwapChain *chain = e->createSwapChain(width, height, SwapChain::CONFIG_READABLE);
    int drawn = 0;
    for (int attempt = 0; attempt < 10 && drawn < captureFrames; attempt++) {
        if (!stage->renderer->beginFrame(chain)) {
            e->flushAndWait();
            continue;
        }
        renderMotionPasses(stage);
        stage->renderer->render(stage->view);
        drawn++;
        if (drawn == captureFrames) {
            stage->renderer->readPixels(0, 0, width, height,
                Texture::PixelBufferDescriptor(out, size_t(width) * height * 4, Texture::Format::RGBA, Texture::Type::UBYTE));
        }
        stage->renderer->endFrame();
    }
    e->flushAndWait();
    e->destroy(chain);
    e->flushAndWait();
    return drawn == captureFrames;
}

void skf_stage_apply_view(SKFStage *stage, const SKFViewDesc *d) {
    View *view = stage->view;
    if (d->hasBloom) {
        View::BloomOptions o;
        o.enabled = d->bloomEnabled;
        setFloat(o.strength, d->bloomStrength);
        setInt(o.resolution, d->bloomResolution);
        setInt(o.levels, d->bloomLevels);
        setBool(o.threshold, d->bloomThreshold);
        setFloat(o.highlight, d->bloomHighlight);
        o.quality = quality(d->bloomQuality);
        o.lensFlare = d->bloomLensFlare;
        view->setBloomOptions(o);
    }
    if (d->hasFog) {
        View::FogOptions o;
        o.enabled = d->fogEnabled;
        setFloat(o.distance, d->fogDistance);
        setFloat(o.maximumOpacity, d->fogMaximumOpacity);
        setFloat(o.height, d->fogHeight);
        setFloat(o.heightFalloff, d->fogHeightFalloff);
        setFloat(o.density, d->fogDensity);
        if (d->hasFogColor) o.color = {d->fogColor[0], d->fogColor[1], d->fogColor[2]};
        o.fogColorFromIbl = d->fogColorFromIbl;
        view->setFogOptions(o);
    }
    if (d->hasVignette) {
        View::VignetteOptions o;
        o.enabled = d->vignetteEnabled;
        setFloat(o.midPoint, d->vignetteMidPoint);
        setFloat(o.roundness, d->vignetteRoundness);
        setFloat(o.feather, d->vignetteFeather);
        if (d->hasVignetteColor) o.color = {d->vignetteColor[0], d->vignetteColor[1], d->vignetteColor[2], 1.0f};
        view->setVignetteOptions(o);
    }
    if (d->hasSsao) {
        View::AmbientOcclusionOptions o;
        o.enabled = d->ssaoEnabled;
        setFloat(o.radius, d->ssaoRadius);
        setFloat(o.power, d->ssaoPower);
        setFloat(o.bias, d->ssaoBias);
        setFloat(o.intensity, d->ssaoIntensity);
        setFloat(o.resolution, d->ssaoResolution);
        o.quality = quality(d->ssaoQuality);
        view->setAmbientOcclusionOptions(o);
    }
    if (d->hasDof) {
        View::DepthOfFieldOptions o;
        o.enabled = d->dofEnabled;
        setFloat(o.cocScale, d->dofCocScale);
        setFloat(o.cocAspectRatio, d->dofCocAspectRatio);
        setFloat(o.maxApertureDiameter, d->dofMaxApertureDiameter);
        setBool(o.nativeResolution, d->dofNativeResolution);
        o.filter = d->dofFilterNone ? View::DepthOfFieldOptions::Filter::NONE : View::DepthOfFieldOptions::Filter::MEDIAN;
        o.maxForegroundCOC = uint8_t(std::min(d->dofMaxForegroundCoc, 32));
        o.maxBackgroundCOC = uint8_t(std::min(d->dofMaxBackgroundCoc, 32));
        o.foregroundRingCount = uint8_t(std::min(d->dofForegroundRingCount, 17));
        o.backgroundRingCount = uint8_t(std::min(d->dofBackgroundRingCount, 17));
        o.fastGatherRingCount = uint8_t(std::min(d->dofFastGatherRingCount, 17));
        view->setDepthOfFieldOptions(o);
    }
    if (d->hasSsr) {
        View::ScreenSpaceReflectionsOptions o;
        o.enabled = d->ssrEnabled;
        setFloat(o.thickness, d->ssrThickness);
        setFloat(o.bias, d->ssrBias);
        setFloat(o.maxDistance, d->ssrMaxDistance);
        setFloat(o.stride, d->ssrStride);
        view->setScreenSpaceReflectionsOptions(o);
    }
    if (d->hasDynamicResolution) {
        View::DynamicResolutionOptions o;
        o.enabled = d->dynamicResolutionEnabled;
        setFloat(o.minScale.x, d->dynamicResolutionMinScale);
        setFloat(o.minScale.y, d->dynamicResolutionMinScale);
        setFloat(o.maxScale.x, d->dynamicResolutionMaxScale);
        setFloat(o.maxScale.y, d->dynamicResolutionMaxScale);
        o.quality = quality(d->dynamicResolutionQuality);
        view->setDynamicResolutionOptions(o);
    }
    if (d->hasVsm) {
        View::VsmShadowOptions o;
        setInt(o.anisotropy, d->vsmAnisotropy);
        setBool(o.mipmapping, d->vsmMipmapping);
        setInt(o.msaaSamples, d->vsmMsaaSamples);
        setBool(o.highPrecision, d->vsmHighPrecision);
        setFloat(o.minVarianceScale, d->vsmMinVarianceScale);
        setFloat(o.lightBleedReduction, d->vsmLightBleedReduction);
        view->setVsmShadowOptions(o);
    }
    if (d->hasSoftShadow) {
        View::SoftShadowOptions o;
        setFloat(o.penumbraScale, d->softShadowPenumbraScale);
        setFloat(o.penumbraRatioScale, d->softShadowPenumbraRatioScale);
        view->setSoftShadowOptions(o);
    }
    if (d->hasMsaa) {
        View::MultiSampleAntiAliasingOptions o;
        o.enabled = d->msaaEnabled;
        setInt(o.sampleCount, d->msaaSampleCount);
        view->setMultiSampleAntiAliasingOptions(o);
    }
    if (d->hasTaa) {
        View::TemporalAntiAliasingOptions o;
        o.enabled = d->taaEnabled;
        setFloat(o.feedback, d->taaFeedback);
        setFloat(o.filterWidth, d->taaFilterWidth);
        setFloat(o.sharpness, d->taaSharpness);
        view->setTemporalAntiAliasingOptions(o);
    }
    view->setAntiAliasing(d->antiAliasingNone ? View::AntiAliasing::NONE : View::AntiAliasing::FXAA);
    view->setDithering(d->ditheringNone ? View::Dithering::NONE : View::Dithering::TEMPORAL);
    view->setPostProcessingEnabled(d->postProcessing);
    view->setShadowingEnabled(d->shadowingEnabled);
    switch (d->shadowType) {
        case 1: view->setShadowType(View::ShadowType::VSM); break;
        case 2: view->setShadowType(View::ShadowType::DPCF); break;
        case 3: view->setShadowType(View::ShadowType::PCSS); break;
        case 4: view->setShadowType(View::ShadowType::PCFd); break;
        default: view->setShadowType(View::ShadowType::PCF); break;
    }
}

void skf_stage_set_shadowing(SKFStage *stage, bool enabled) { stage->view->setShadowingEnabled(enabled); }

SKFViewFlags skf_stage_view_flags(SKFStage *stage) {
    View *view = stage->view;
    SKFViewFlags flags;
    flags.shadowing = view->isShadowingEnabled();
    flags.vsm = view->getShadowType() == View::ShadowType::VSM;
    flags.fog = view->getFogOptions().enabled;
    flags.ssr = view->getScreenSpaceReflectionsOptions().enabled;
    flags.ambientOcclusion = view->getAmbientOcclusionOptions().enabled;
    flags.temporalAntiAliasing = view->getTemporalAntiAliasingOptions().enabled;
    return flags;
}

void skf_stage_set_color_grading(SKFStage *stage, int32_t toneMapper, float exposure, float saturation, bool luminanceScaling, bool gamutMapping) {
    ToneMapper *mapper;
    switch (toneMapper) {
        case 1: mapper = new ACESLegacyToneMapper(); break;
        case 2: mapper = new FilmicToneMapper(); break;
        case 3: mapper = new LinearToneMapper(); break;
        case 4: mapper = new PBRNeutralToneMapper(); break;
        case 5: mapper = new AgxToneMapper(); break;
        case 6: mapper = new GenericToneMapper(); break;
        default: mapper = new ACESToneMapper(); break;
    }
    ColorGrading *grading = ColorGrading::Builder()
        .toneMapper(mapper)
        .exposure(exposure)
        .saturation(saturation)
        .luminanceScaling(luminanceScaling)
        .gamutMapping(gamutMapping)
        .build(*stage->engine);
    delete mapper;
    stage->view->setColorGrading(grading);
    if (stage->colorGrading) stage->engine->destroy(stage->colorGrading);
    stage->colorGrading = grading;
}

bool skf_stage_set_indirect_light(SKFStage *stage, const void *ktx, size_t length, float intensity) {
    image::Ktx1Bundle bundle(static_cast<const uint8_t *>(ktx), uint32_t(length));
    float3 harmonics[9];
    if (!bundle.getSphericalHarmonics(harmonics)) return false;
    auto *owned = new image::Ktx1Bundle(static_cast<const uint8_t *>(ktx), uint32_t(length));
    Texture *cube = ktxreader::Ktx1Reader::createTexture(stage->engine, owned, false);
    if (!cube) return false;
    IndirectLight *light = IndirectLight::Builder()
        .reflections(cube)
        .irradiance(3, harmonics)
        .intensity(intensity)
        .rotation(mat3f())
        .build(*stage->engine);
    stage->scene->setIndirectLight(light);
    if (stage->indirectLight) stage->engine->destroy(stage->indirectLight);
    if (stage->reflections) stage->engine->destroy(stage->reflections);
    stage->indirectLight = light;
    stage->reflections = cube;
    return true;
}

bool skf_stage_set_skybox(SKFStage *stage, const void *ktx, size_t length) {
    auto *owned = new image::Ktx1Bundle(static_cast<const uint8_t *>(ktx), uint32_t(length));
    Texture *cube = ktxreader::Ktx1Reader::createTexture(stage->engine, owned, false);
    if (!cube) return false;
    Skybox *skybox = Skybox::Builder().environment(cube).showSun(true).build(*stage->engine);
    stage->scene->setSkybox(skybox);
    if (stage->skybox) stage->engine->destroy(stage->skybox);
    if (stage->skyboxTexture) stage->engine->destroy(stage->skyboxTexture);
    stage->skybox = skybox;
    stage->skyboxTexture = cube;
    return true;
}

void skf_light_create(SKFEngine *engine, uint32_t entity, SKFLightType type, bool castShadows) {
    LightManager::Type kind = type == SKFLightPoint ? LightManager::Type::POINT
                            : type == SKFLightSpot ? LightManager::Type::SPOT
                                                   : LightManager::Type::DIRECTIONAL;
    LightManager::Builder(kind).direction({0, 0, -1}).castShadows(castShadows).build(*E(engine), entityOf(entity));
}

static LightManager::Instance lightOf(SKFEngine *engine, uint32_t entity) {
    return E(engine)->getLightManager().getInstance(entityOf(entity));
}

void skf_light_set_color(SKFEngine *engine, uint32_t entity, float r, float g, float b) {
    E(engine)->getLightManager().setColor(lightOf(engine, entity), {r, g, b});
}

void skf_light_set_intensity(SKFEngine *engine, uint32_t entity, float lux) {
    E(engine)->getLightManager().setIntensity(lightOf(engine, entity), lux);
}

void skf_light_set_intensity_candela(SKFEngine *engine, uint32_t entity, float candela) {
    E(engine)->getLightManager().setIntensityCandela(lightOf(engine, entity), candela);
}

void skf_light_set_spot_cone(SKFEngine *engine, uint32_t entity, float inner, float outer) {
    E(engine)->getLightManager().setSpotLightCone(lightOf(engine, entity), inner, outer);
}

void skf_light_set_falloff(SKFEngine *engine, uint32_t entity, float radius) {
    E(engine)->getLightManager().setFalloff(lightOf(engine, entity), radius);
}

SKFRenderableBuilder *skf_renderable_begin(size_t count) { return new SKFRenderableBuilder(count); }

void skf_renderable_geometry(SKFRenderableBuilder *builder, size_t index, SKFVertexBuffer *vertices, SKFIndexBuffer *indices, size_t offset, size_t count) {
    builder->builder.geometry(index, RenderableManager::PrimitiveType::TRIANGLES, VB(vertices), IB(indices), offset, count);
}

void skf_renderable_material(SKFRenderableBuilder *builder, size_t index, SKFMaterialInstance *instance) {
    builder->builder.material(index, MI(instance));
}

void skf_renderable_build(SKFRenderableBuilder *builder, SKFEngine *engine, uint32_t entity, SKFBox box, bool castShadows, bool receiveShadows, uint16_t instances) {
    builder->builder
        .boundingBox({{box.cx, box.cy, box.cz}, {box.hx, box.hy, box.hz}})
        .culling(false)
        .castShadows(castShadows)
        .receiveShadows(receiveShadows);
    if (instances > 0) builder->builder.instances(instances);
    builder->builder.build(*E(engine), entityOf(entity));
    delete builder;
}

void skf_renderable_set_geometry(SKFEngine *engine, uint32_t entity, size_t index, SKFVertexBuffer *vertices, SKFIndexBuffer *indices, size_t offset, size_t count) {
    auto &rm = E(engine)->getRenderableManager();
    rm.setGeometryAt(rm.getInstance(entityOf(entity)), index, RenderableManager::PrimitiveType::TRIANGLES, VB(vertices), IB(indices), offset, count);
}

void skf_renderable_set_box(SKFEngine *engine, uint32_t entity, SKFBox box) {
    auto &rm = E(engine)->getRenderableManager();
    rm.setAxisAlignedBoundingBox(rm.getInstance(entityOf(entity)), {{box.cx, box.cy, box.cz}, {box.hx, box.hy, box.hz}});
}

SKFVertexBuffer *skf_vertex_buffer_create(SKFEngine *engine, uint32_t vertexCount, bool withFlow) {
    auto builder = VertexBuffer::Builder()
        .vertexCount(vertexCount)
        .bufferCount(withFlow ? 5 : 4)
        .attribute(VertexAttribute::POSITION, 0, VertexBuffer::AttributeType::FLOAT3)
        .attribute(VertexAttribute::TANGENTS, 1, VertexBuffer::AttributeType::SHORT4)
        .normalized(VertexAttribute::TANGENTS)
        .attribute(VertexAttribute::COLOR, 2, VertexBuffer::AttributeType::UBYTE4)
        .normalized(VertexAttribute::COLOR)
        .attribute(VertexAttribute::UV0, 3, VertexBuffer::AttributeType::FLOAT2);
    if (withFlow) builder.attribute(VertexAttribute::CUSTOM0, 4, VertexBuffer::AttributeType::FLOAT4);
    return reinterpret_cast<SKFVertexBuffer *>(builder.build(*E(engine)));
}

void skf_vertex_buffer_set(SKFEngine *engine, SKFVertexBuffer *buffer, uint32_t index, const void *bytes, size_t length) {
    VB(buffer)->setBufferAt(*E(engine), uint8_t(index), backend::BufferDescriptor(copyBytes(bytes, length), length, freeBuffer));
}

void skf_vertex_buffer_destroy(SKFEngine *engine, SKFVertexBuffer *buffer) { E(engine)->destroy(VB(buffer)); }

SKFIndexBuffer *skf_index_buffer_create(SKFEngine *engine, uint32_t indexCount) {
    return reinterpret_cast<SKFIndexBuffer *>(IndexBuffer::Builder().indexCount(indexCount).bufferType(IndexBuffer::IndexType::UINT).build(*E(engine)));
}

void skf_index_buffer_set(SKFEngine *engine, SKFIndexBuffer *buffer, const uint32_t *indices, size_t count) {
    size_t length = count * sizeof(uint32_t);
    IB(buffer)->setBuffer(*E(engine), backend::BufferDescriptor(copyBytes(indices, length), length, freeBuffer));
}

void skf_index_buffer_destroy(SKFEngine *engine, SKFIndexBuffer *buffer) { E(engine)->destroy(IB(buffer)); }

void skf_orientation(uint32_t vertexCount, const float *positions, const float *normals, const float *uvs, const float *tangents,
                     const uint32_t *indices, size_t triangleCount, int16_t *out) {
    geometry::SurfaceOrientation::Builder builder;
    builder.vertexCount(vertexCount);
    auto *n = reinterpret_cast<const float3 *>(normals);
    auto *p = reinterpret_cast<const float3 *>(positions);
    auto *t = reinterpret_cast<const uint3 *>(indices);
    if (normals && tangents) {
        builder.normals(n).tangents(reinterpret_cast<const float4 *>(tangents));
    } else if (normals && uvs) {
        builder.normals(n).uvs(reinterpret_cast<const float2 *>(uvs)).positions(p).triangleCount(triangleCount).triangles(t);
    } else if (normals) {
        builder.normals(n);
    } else {
        builder.positions(p).triangleCount(triangleCount).triangles(t);
    }
    geometry::SurfaceOrientation *orientation = builder.build();
    if (!orientation) {
        std::memset(out, 0, size_t(vertexCount) * 4 * sizeof(int16_t));
        return;
    }
    orientation->getQuats(reinterpret_cast<short4 *>(out), vertexCount);
    delete orientation;
}

SKFMaterialFault skf_material_find_fault(const void *bytes, size_t length) {
    auto *cursor = static_cast<const uint8_t *>(bytes);
    size_t left = length;
    uint32_t version = 0;
    bool hasMetalCode = false, hasMetalText = false, hasMetalLibrary = false, hasMetalLibraryData = false;
    do {
        uint64_t type;
        uint32_t size;
        if (left < sizeof(type) + sizeof(size)) return SKFMaterialDamaged;
        std::memcpy(&type, cursor, sizeof(type));
        std::memcpy(&size, cursor + sizeof(type), sizeof(size));
        cursor += sizeof(type) + sizeof(size);
        left -= sizeof(type) + sizeof(size);
        if (size > left) return SKFMaterialDamaged;
        if (type == filamat::MaterialVersion && size >= sizeof(version)) std::memcpy(&version, cursor, sizeof(version));
        hasMetalCode |= type == filamat::MaterialMetal;
        hasMetalText |= type == filamat::DictionaryText;
        hasMetalLibrary |= type == filamat::MaterialMetalLibrary;
        hasMetalLibraryData |= type == filamat::DictionaryMetalLibrary;
        cursor += size;
        left -= size;
    } while (left > 0);
    if (version != MATERIAL_VERSION) return SKFMaterialOtherVersion;
    bool hasMetal = (hasMetalCode && hasMetalText) || (hasMetalLibrary && hasMetalLibraryData);
    return hasMetal ? SKFMaterialUsable : SKFMaterialWithoutMetal;
}

SKFMaterial *skf_material_create(SKFEngine *engine, const void *bytes, size_t length) {
    return reinterpret_cast<SKFMaterial *>(Material::Builder().package(bytes, length).build(*E(engine)));
}

void skf_material_destroy(SKFEngine *engine, SKFMaterial *material) { E(engine)->destroy(M(material)); }

bool skf_material_has_parameter(SKFMaterial *material, const char *name) { return M(material)->hasParameter(name); }

bool skf_material_is_unlit(SKFMaterial *material) { return M(material)->getShading() == Shading::UNLIT; }

void skf_material_compile(SKFMaterial *material, SKFCompilePriority priority, uint32_t variants) {
    auto queue = priority == SKFCompileLow ? backend::CompilerPriorityQueue::LOW : backend::CompilerPriorityQueue::HIGH;
    M(material)->compile(queue, UserVariantFilterMask(variants));
}

SKFMaterialInstance *skf_instance_create(SKFMaterial *material, const char *name) {
    return reinterpret_cast<SKFMaterialInstance *>(M(material)->createInstance(name));
}

void skf_instance_destroy(SKFEngine *engine, SKFMaterialInstance *instance) { E(engine)->destroy(MI(instance)); }

SKFMaterial *skf_instance_material(SKFMaterialInstance *instance) {
    return reinterpret_cast<SKFMaterial *>(const_cast<Material *>(MI(instance)->getMaterial()));
}

void skf_instance_set_float(SKFMaterialInstance *instance, const char *name, float x) { MI(instance)->setParameter(name, x); }

void skf_instance_set_float3(SKFMaterialInstance *instance, const char *name, float x, float y, float z) {
    MI(instance)->setParameter(name, float3{x, y, z});
}

void skf_instance_set_float4(SKFMaterialInstance *instance, const char *name, float x, float y, float z, float w) {
    MI(instance)->setParameter(name, float4{x, y, z, w});
}

void skf_instance_set_float4_array(SKFMaterialInstance *instance, const char *name, const float *values, size_t count) {
    MI(instance)->setParameter(name, reinterpret_cast<const float4 *>(values), count);
}

void skf_instance_set_texture(SKFMaterialInstance *instance, const char *name, SKFTexture *texture, SKFSamplerKind sampler) {
    TextureSampler s = sampler == SKFSamplerNearestClamp
        ? TextureSampler(TextureSampler::MinFilter::NEAREST, TextureSampler::MagFilter::NEAREST, TextureSampler::WrapMode::CLAMP_TO_EDGE)
        : TextureSampler(TextureSampler::MinFilter::LINEAR_MIPMAP_LINEAR, TextureSampler::MagFilter::LINEAR, TextureSampler::WrapMode::REPEAT);
    MI(instance)->setParameter(name, T(texture), s);
}

static Texture::InternalFormat internalFormat(SKFTextureFormat format) {
    switch (format) {
        case SKFTextureRGBA32F: return Texture::InternalFormat::RGBA32F;
        case SKFTextureSRGB8A8: return Texture::InternalFormat::SRGB8_A8;
        case SKFTextureAstcRGBA: return Texture::InternalFormat::RGBA_ASTC_4x4;
        case SKFTextureAstcSRGB: return Texture::InternalFormat::SRGB8_ALPHA8_ASTC_4x4;
        default: return Texture::InternalFormat::RGBA8;
    }
}

SKFTexture *skf_texture_create(SKFEngine *engine, uint32_t width, uint32_t height, uint32_t depth, uint8_t levels,
                               SKFTextureFormat format, bool isArray, bool mipmappable) {
    auto usage = Texture::Usage::DEFAULT;
    if (mipmappable) usage = usage | Texture::Usage::GEN_MIPMAPPABLE;
    Texture *texture = Texture::Builder()
        .width(width).height(height).depth(depth)
        .levels(levels)
        .sampler(isArray ? Texture::Sampler::SAMPLER_2D_ARRAY : Texture::Sampler::SAMPLER_2D)
        .format(internalFormat(format))
        .usage(usage)
        .build(*E(engine));
    return reinterpret_cast<SKFTexture *>(texture);
}

void skf_texture_set_image(SKFEngine *engine, SKFTexture *texture, uint32_t level, uint32_t x, uint32_t y, uint32_t z,
                           uint32_t width, uint32_t height, uint32_t depth, const void *bytes, size_t length, SKFTextureFormat format) {
    void *copy = copyBytes(bytes, length);
    switch (format) {
        case SKFTextureAstcRGBA:
        case SKFTextureAstcSRGB: {
            auto type = format == SKFTextureAstcSRGB ? Texture::CompressedType::SRGB8_ALPHA8_ASTC_4x4 : Texture::CompressedType::RGBA_ASTC_4x4;
            T(texture)->setImage(*E(engine), level, x, y, z, width, height, depth,
                                 Texture::PixelBufferDescriptor(copy, length, type, uint32_t(length), freeBuffer));
            break;
        }
        case SKFTextureRGBA32F:
            T(texture)->setImage(*E(engine), level, x, y, z, width, height, depth,
                                 Texture::PixelBufferDescriptor(copy, length, Texture::Format::RGBA, Texture::Type::FLOAT, freeBuffer));
            break;
        default:
            T(texture)->setImage(*E(engine), level, x, y, z, width, height, depth,
                                 Texture::PixelBufferDescriptor(copy, length, Texture::Format::RGBA, Texture::Type::UBYTE, freeBuffer));
            break;
    }
}

void skf_texture_generate_mipmaps(SKFEngine *engine, SKFTexture *texture) { T(texture)->generateMipmaps(*E(engine)); }

uint8_t skf_texture_levels(SKFTexture *texture) { return uint8_t(T(texture)->getLevels()); }

void skf_texture_destroy(SKFEngine *engine, SKFTexture *texture) { E(engine)->destroy(T(texture)); }


static const float motionPassTriangle[] = {-1, -1, 0, 1, 3, -1, 0, 1, -1, 3, 0, 1};
static const uint16_t motionPassIndices[] = {0, 1, 2};

SKFMotionPass *skf_motion_pass_create(SKFStage *stage, SKFMaterial *material, SKFTexture *table, uint32_t rows) {
    Engine *e = stage->engine;
    auto *pass = new SKFMotionPass();
    pass->output = Texture::Builder()
        .width(4).height(rows)
        .levels(1)
        .sampler(Texture::Sampler::SAMPLER_2D)
        .format(Texture::InternalFormat::RGBA32F)
        .usage(Texture::Usage::COLOR_ATTACHMENT | Texture::Usage::SAMPLEABLE)
        .build(*e);
    pass->target = RenderTarget::Builder().texture(RenderTarget::AttachmentPoint::COLOR, pass->output).build(*e);
    pass->vertices = VertexBuffer::Builder()
        .vertexCount(3)
        .bufferCount(1)
        .attribute(VertexAttribute::POSITION, 0, VertexBuffer::AttributeType::FLOAT4)
        .build(*e);
    pass->vertices->setBufferAt(*e, 0, backend::BufferDescriptor(motionPassTriangle, sizeof(motionPassTriangle)));
    pass->indices = IndexBuffer::Builder().indexCount(3).bufferType(IndexBuffer::IndexType::USHORT).build(*e);
    pass->indices->setBuffer(*e, backend::BufferDescriptor(motionPassIndices, sizeof(motionPassIndices)));
    pass->instance = M(material)->createInstance("motionPass");
    pass->instance->setParameter("instanceTransforms", T(table),
        TextureSampler(TextureSampler::MinFilter::NEAREST, TextureSampler::MagFilter::NEAREST, TextureSampler::WrapMode::CLAMP_TO_EDGE));
    pass->renderable = EntityManager::get().create();
    RenderableManager::Builder(1)
        .geometry(0, RenderableManager::PrimitiveType::TRIANGLES, pass->vertices, pass->indices, 0, 3)
        .material(0, pass->instance)
        .boundingBox({{0, 0, 0}, {1, 1, 1}})
        .culling(false)
        .castShadows(false)
        .receiveShadows(false)
        .build(*e, pass->renderable);
    pass->scene = e->createScene();
    pass->scene->addEntity(pass->renderable);
    pass->cameraEntity = EntityManager::get().create();
    pass->camera = e->createCamera(pass->cameraEntity);
    pass->view = e->createView();
    pass->view->setScene(pass->scene);
    pass->view->setCamera(pass->camera);
    pass->view->setRenderTarget(pass->target);
    pass->view->setViewport({0, 0, 4, rows});
    pass->view->setPostProcessingEnabled(false);
    pass->view->setShadowingEnabled(false);
    pass->view->setAntiAliasing(View::AntiAliasing::NONE);
    pass->view->setDithering(View::Dithering::NONE);
    pass->view->setFrustumCullingEnabled(false);
    stage->motionPasses.push_back(pass);
    return pass;
}

SKFTexture *skf_motion_pass_output(SKFMotionPass *pass) { return reinterpret_cast<SKFTexture *>(pass->output); }

void skf_motion_pass_set_uniforms(SKFMotionPass *pass, const float *values, size_t count) {
    pass->instance->setParameter("motion", reinterpret_cast<const float4 *>(values), count / 4);
}

void skf_motion_pass_set_enabled(SKFMotionPass *pass, bool enabled) { pass->enabled = enabled; }

void skf_motion_pass_destroy(SKFStage *stage, SKFMotionPass *pass) {
    Engine *e = stage->engine;
    auto &passes = stage->motionPasses;
    passes.erase(std::remove(passes.begin(), passes.end(), pass), passes.end());
    e->destroy(pass->view);
    e->destroy(pass->scene);
    e->destroy(pass->renderable);
    EntityManager::get().destroy(pass->renderable);
    e->destroyCameraComponent(pass->cameraEntity);
    EntityManager::get().destroy(pass->cameraEntity);
    e->destroy(pass->instance);
    e->destroy(pass->vertices);
    e->destroy(pass->indices);
    e->destroy(pass->target);
    e->destroy(pass->output);
    delete pass;
}

}
