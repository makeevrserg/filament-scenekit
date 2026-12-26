#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct SKFEngine SKFEngine;
typedef struct SKFStage SKFStage;
typedef struct SKFSwapChain SKFSwapChain;
typedef struct SKFMaterial SKFMaterial;
typedef struct SKFMaterialInstance SKFMaterialInstance;
typedef struct SKFVertexBuffer SKFVertexBuffer;
typedef struct SKFIndexBuffer SKFIndexBuffer;
typedef struct SKFTexture SKFTexture;
typedef struct SKFRenderableBuilder SKFRenderableBuilder;
typedef struct SKFMotionPass SKFMotionPass;

typedef enum {
    SKFLightPoint = 0,
    SKFLightSpot = 1,
    SKFLightDirectional = 2,
} SKFLightType;

typedef enum {
    SKFTextureRGBA32F = 0,
    SKFTextureRGBA8 = 1,
    SKFTextureSRGB8A8 = 2,
    SKFTextureAstcRGBA = 3,
    SKFTextureAstcSRGB = 4,
} SKFTextureFormat;

typedef enum {
    SKFSamplerNearestClamp = 0,
    SKFSamplerLinearMipmapRepeat = 1,
} SKFSamplerKind;

typedef enum {
    SKFMaterialUsable = 0,
    SKFMaterialDamaged = 1,
    SKFMaterialOtherVersion = 2,
    SKFMaterialWithoutMetal = 3,
} SKFMaterialFault;

typedef enum {
    SKFCompileHigh = 0,
    SKFCompileLow = 1,
} SKFCompilePriority;

enum {
    SKFVariantDirectionalLighting = 0x01,
    SKFVariantDynamicLighting = 0x02,
    SKFVariantShadowReceiver = 0x04,
    SKFVariantSkinning = 0x08,
    SKFVariantFog = 0x10,
    SKFVariantVsm = 0x20,
    SKFVariantSsr = 0x40,
    SKFVariantAll = 0x1ff,
};

typedef struct {
    bool shadowing;
    bool vsm;
    bool fog;
    bool ssr;
    bool ambientOcclusion;
    bool temporalAntiAliasing;
} SKFViewFlags;

typedef struct {
    float cx, cy, cz, hx, hy, hz;
} SKFBox;

/* Optional fields: NAN for an unset float, INT32_MIN for an unset int, -1 for an unset bool. */
typedef struct {
    bool hasBloom;
    bool bloomEnabled;
    float bloomStrength;
    int32_t bloomResolution;
    int32_t bloomLevels;
    int8_t bloomThreshold;
    float bloomHighlight;
    int32_t bloomQuality;
    bool bloomLensFlare;

    bool hasFog;
    bool fogEnabled;
    float fogDistance;
    float fogMaximumOpacity;
    float fogHeight;
    float fogHeightFalloff;
    float fogDensity;
    bool hasFogColor;
    float fogColor[3];
    bool fogColorFromIbl;

    bool hasVignette;
    bool vignetteEnabled;
    float vignetteMidPoint;
    float vignetteRoundness;
    float vignetteFeather;
    bool hasVignetteColor;
    float vignetteColor[3];

    bool hasSsao;
    bool ssaoEnabled;
    float ssaoRadius;
    float ssaoPower;
    float ssaoBias;
    float ssaoIntensity;
    float ssaoResolution;
    int32_t ssaoQuality;

    bool hasDof;
    bool dofEnabled;
    float dofCocScale;
    float dofCocAspectRatio;
    float dofMaxApertureDiameter;
    int8_t dofNativeResolution;
    bool dofFilterNone;
    int32_t dofMaxForegroundCoc;
    int32_t dofMaxBackgroundCoc;
    int32_t dofForegroundRingCount;
    int32_t dofBackgroundRingCount;
    int32_t dofFastGatherRingCount;

    bool hasSsr;
    bool ssrEnabled;
    float ssrThickness;
    float ssrBias;
    float ssrMaxDistance;
    float ssrStride;

    bool hasDynamicResolution;
    bool dynamicResolutionEnabled;
    float dynamicResolutionMinScale;
    float dynamicResolutionMaxScale;
    int32_t dynamicResolutionQuality;

    bool hasVsm;
    int32_t vsmAnisotropy;
    int8_t vsmMipmapping;
    int32_t vsmMsaaSamples;
    int8_t vsmHighPrecision;
    float vsmMinVarianceScale;
    float vsmLightBleedReduction;

    bool hasSoftShadow;
    float softShadowPenumbraScale;
    float softShadowPenumbraRatioScale;

    bool hasMsaa;
    bool msaaEnabled;
    int32_t msaaSampleCount;

    bool hasTaa;
    bool taaEnabled;
    float taaFeedback;
    float taaFilterWidth;
    float taaSharpness;

    bool antiAliasingNone;
    bool ditheringNone;
    bool postProcessing;
    bool shadowingEnabled;
    int32_t shadowType;
} SKFViewDesc;

SKFEngine *skf_engine_create(void);
void skf_engine_destroy(SKFEngine *engine);
void skf_engine_flush(SKFEngine *engine);
void skf_engine_flush_and_wait(SKFEngine *engine);
bool skf_engine_astc_supported(SKFEngine *engine);
uint32_t skf_engine_max_texture_size(SKFEngine *engine);

SKFSwapChain *skf_swapchain_create(SKFEngine *engine, void *metalLayer);
void skf_swapchain_destroy(SKFEngine *engine, SKFSwapChain *swapChain);

uint32_t skf_entity_create(SKFEngine *engine, bool withTransform);
void skf_entity_destroy(SKFEngine *engine, uint32_t entity);
void skf_transform_set(SKFEngine *engine, uint32_t entity, const float *matrix);

SKFStage *skf_stage_create(SKFEngine *engine);
void skf_stage_destroy(SKFStage *stage);
void skf_stage_set_clear_color(SKFStage *stage, float r, float g, float b, float a);
void skf_stage_set_viewport(SKFStage *stage, uint32_t width, uint32_t height);
void skf_stage_set_frustum(SKFStage *stage, double left, double right, double bottom, double top, double near, double far);
void skf_stage_set_vertical_fov(SKFStage *stage, double degrees, double aspect, double near, double far);
void skf_stage_set_projection(SKFStage *stage, const double *matrix, double near, double far);
void skf_stage_set_camera_model(SKFStage *stage, const float *matrix);
void skf_stage_set_exposure(SKFStage *stage, float aperture, float shutter, float iso);
void skf_stage_add(SKFStage *stage, uint32_t entity);
void skf_stage_remove(SKFStage *stage, uint32_t entity);
size_t skf_stage_renderable_count(SKFStage *stage);
bool skf_stage_render(SKFStage *stage, SKFSwapChain *swapChain, uint64_t vsyncNanos);
/* Draws the view twice offscreen and writes the second frame: width*height RGBA8 pixels, top row first. */
bool skf_stage_capture(SKFStage *stage, uint32_t width, uint32_t height, uint8_t *out);
void skf_stage_apply_view(SKFStage *stage, const SKFViewDesc *desc);
void skf_stage_set_shadowing(SKFStage *stage, bool enabled);
SKFViewFlags skf_stage_view_flags(SKFStage *stage);
void skf_stage_set_color_grading(SKFStage *stage, int32_t toneMapper, float exposure, float saturation, bool luminanceScaling, bool gamutMapping);
bool skf_stage_set_indirect_light(SKFStage *stage, const void *ktx, size_t length, float intensity);
bool skf_stage_set_skybox(SKFStage *stage, const void *ktx, size_t length);

void skf_light_create(SKFEngine *engine, uint32_t entity, SKFLightType type, bool castShadows);
void skf_light_set_color(SKFEngine *engine, uint32_t entity, float r, float g, float b);
void skf_light_set_intensity(SKFEngine *engine, uint32_t entity, float lux);
void skf_light_set_intensity_candela(SKFEngine *engine, uint32_t entity, float candela);
void skf_light_set_spot_cone(SKFEngine *engine, uint32_t entity, float inner, float outer);
void skf_light_set_falloff(SKFEngine *engine, uint32_t entity, float radius);

SKFRenderableBuilder *skf_renderable_begin(size_t count);
void skf_renderable_geometry(SKFRenderableBuilder *builder, size_t index, SKFVertexBuffer *vertices, SKFIndexBuffer *indices, size_t offset, size_t count);
void skf_renderable_material(SKFRenderableBuilder *builder, size_t index, SKFMaterialInstance *instance);
void skf_renderable_build(SKFRenderableBuilder *builder, SKFEngine *engine, uint32_t entity, SKFBox box, bool castShadows, bool receiveShadows, uint16_t instances);
void skf_renderable_set_geometry(SKFEngine *engine, uint32_t entity, size_t index, SKFVertexBuffer *vertices, SKFIndexBuffer *indices, size_t offset, size_t count);
void skf_renderable_set_box(SKFEngine *engine, uint32_t entity, SKFBox box);

SKFVertexBuffer *skf_vertex_buffer_create(SKFEngine *engine, uint32_t vertexCount, bool withFlow);
void skf_vertex_buffer_set(SKFEngine *engine, SKFVertexBuffer *buffer, uint32_t index, const void *bytes, size_t length);
void skf_vertex_buffer_destroy(SKFEngine *engine, SKFVertexBuffer *buffer);
SKFIndexBuffer *skf_index_buffer_create(SKFEngine *engine, uint32_t indexCount);
void skf_index_buffer_set(SKFEngine *engine, SKFIndexBuffer *buffer, const uint32_t *indices, size_t count);
void skf_index_buffer_destroy(SKFEngine *engine, SKFIndexBuffer *buffer);
/* Writes vertexCount short4 tangent-frame quaternions into out. Any of normals, uvs, tangents may be NULL. */
void skf_orientation(uint32_t vertexCount, const float *positions, const float *normals, const float *uvs, const float *tangents,
                     const uint32_t *indices, size_t triangleCount, int16_t *out);

/* Filament ends the process on a package with one of these faults, so check a package before skf_material_create. */
SKFMaterialFault skf_material_find_fault(const void *bytes, size_t length);
SKFMaterial *skf_material_create(SKFEngine *engine, const void *bytes, size_t length);
void skf_material_destroy(SKFEngine *engine, SKFMaterial *material);
bool skf_material_has_parameter(SKFMaterial *material, const char *name);
bool skf_material_is_unlit(SKFMaterial *material);
void skf_material_compile(SKFMaterial *material, SKFCompilePriority priority, uint32_t variants);

SKFMaterialInstance *skf_instance_create(SKFMaterial *material, const char *name);
void skf_instance_destroy(SKFEngine *engine, SKFMaterialInstance *instance);
SKFMaterial *skf_instance_material(SKFMaterialInstance *instance);
void skf_instance_set_float(SKFMaterialInstance *instance, const char *name, float x);
void skf_instance_set_float3(SKFMaterialInstance *instance, const char *name, float x, float y, float z);
void skf_instance_set_float4(SKFMaterialInstance *instance, const char *name, float x, float y, float z, float w);
void skf_instance_set_float4_array(SKFMaterialInstance *instance, const char *name, const float *values, size_t count);
void skf_instance_set_texture(SKFMaterialInstance *instance, const char *name, SKFTexture *texture, SKFSamplerKind sampler);

SKFTexture *skf_texture_create(SKFEngine *engine, uint32_t width, uint32_t height, uint32_t depth, uint8_t levels,
                               SKFTextureFormat format, bool isArray, bool mipmappable);
void skf_texture_set_image(SKFEngine *engine, SKFTexture *texture, uint32_t level, uint32_t x, uint32_t y, uint32_t z,
                           uint32_t width, uint32_t height, uint32_t depth, const void *bytes, size_t length, SKFTextureFormat format);
void skf_texture_generate_mipmaps(SKFEngine *engine, SKFTexture *texture);
uint8_t skf_texture_levels(SKFTexture *texture);
void skf_texture_destroy(SKFEngine *engine, SKFTexture *texture);

SKFMotionPass *skf_motion_pass_create(SKFStage *stage, SKFMaterial *material, SKFTexture *table, uint32_t rows);
SKFTexture *skf_motion_pass_output(SKFMotionPass *pass);
void skf_motion_pass_set_uniforms(SKFMotionPass *pass, const float *values, size_t count);
void skf_motion_pass_set_enabled(SKFMotionPass *pass, bool enabled);
void skf_motion_pass_destroy(SKFStage *stage, SKFMotionPass *pass);

#ifdef __cplusplus
}
#endif
