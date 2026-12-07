#version 300 es
precision mediump float;
precision mediump int;
struct MaterialInputs
{
vec4 baseColor;
float roughness;
float metallic;
float reflectance;
float ambientOcclusion;
vec4 emissive;
vec3 sheenColor;
float sheenRoughness;
float iridescence;
float iridescenceIor;
float iridescenceThickness;
float clearCoat;
float clearCoatRoughness;
float anisotropy;
vec3 anisotropyDirection;
vec4 postLightingColor;
float postLightingMixFactor;
};
struct NodeCtx
{
highp vec2 uv0;
highp vec2 uv1;
highp vec3 pos;
highp vec3 normal;
highp vec3 wpos;
highp vec3 wnormal;
highp float index;
};
struct PixelParams
{
vec3 diffuseColor;
float perceptualRoughness;
vec3 f0;
float roughness;
vec3 dfg;
vec3 energyCompensation;
};
struct Light
{
vec4 colorIntensity;
vec3 l;
float attenuation;
highp vec3 worldPosition;
float NoL;
highp vec3 direction;
float zLight;
bool castsShadows;
bool contactShadows;
uint lightType;
int shadowIndex;
int channels;
};
struct FroxelParams
{
uint recordOffset;
uint count;
};
struct PerRenderableData
{
highp mat4 worldFromModelMatrix;
highp mat3 worldFromModelNormalMatrix;
highp int morphTargetCount;
highp int flagsChannels;
highp int objectId;
highp float userData;
highp mat4 prevWorldFromWorldMatrix;
highp vec4 reserved[4];
};
#ifndef SPIRV_CROSS_CONSTANT_ID_1
#define SPIRV_CROSS_CONSTANT_ID_1 64
#endif
const int CONFIG_MAX_INSTANCES=SPIRV_CROSS_CONSTANT_ID_1;
#ifndef SPIRV_CROSS_CONSTANT_ID_9
#define SPIRV_CROSS_CONSTANT_ID_9 3
#endif
const int CONFIG_SH_BANDS_COUNT=SPIRV_CROSS_CONSTANT_ID_9;
const bool _2=(CONFIG_SH_BANDS_COUNT>=2);
const bool _3=(CONFIG_SH_BANDS_COUNT>=3);
#ifndef SPIRV_CROSS_CONSTANT_ID_2
#define SPIRV_CROSS_CONSTANT_ID_2 false
#endif
const bool CONFIG_STATIC_TEXTURE_TARGET_WORKAROUND=SPIRV_CROSS_CONSTANT_ID_2;
#ifndef SPIRV_CROSS_CONSTANT_ID_17
#define SPIRV_CROSS_CONSTANT_ID_17 false
#endif
const bool RUNTIME_CONFIG_HAS_EXTRA_DIRECTIONAL_LIGHTS=SPIRV_CROSS_CONSTANT_ID_17;
const bool _4=(!RUNTIME_CONFIG_HAS_EXTRA_DIRECTIONAL_LIGHTS);
#ifndef SPIRV_CROSS_CONSTANT_ID_4
#define SPIRV_CROSS_CONSTANT_ID_4 1024
#endif
const int CONFIG_FROXEL_BUFFER_HEIGHT=SPIRV_CROSS_CONSTANT_ID_4;
#ifndef SPIRV_CROSS_CONSTANT_ID_11
#define SPIRV_CROSS_CONSTANT_ID_11 1024
#endif
const int CONFIG_FROXEL_RECORD_BUFFER_HEIGHT=SPIRV_CROSS_CONSTANT_ID_11;
#ifndef SPIRV_CROSS_CONSTANT_ID_16
#define SPIRV_CROSS_CONSTANT_ID_16 true
#endif
const bool RUNTIME_CONFIG_HAS_DYNAMIC_LIGHTING=SPIRV_CROSS_CONSTANT_ID_16;
#ifndef SPIRV_CROSS_CONSTANT_ID_7
#define SPIRV_CROSS_CONSTANT_ID_7 false
#endif
const bool CONFIG_DEBUG_FROXEL_VISUALIZATION=SPIRV_CROSS_CONSTANT_ID_7;
const vec3 _1899[17]=vec3[](vec3(0.0),vec3(0.0,0.0,0.1647),vec3(0.0,0.0,0.3647),vec3(0.0,0.0,0.6647),vec3(0.0,0.0,0.9647),vec3(0.0,0.9255,0.9255),vec3(0.0,0.5647,0.0),vec3(0.0,0.7843,0.0),vec3(1.0,1.0,0.0),vec3(0.90588,0.75294,0.0),vec3(1.0,0.5647,0.0),vec3(1.0,0.0,0.0),vec3(0.8392,0.0,0.0),vec3(1.0,0.0,1.0),vec3(0.6,0.3333,0.7882),vec3(1.0),vec3(1.0));
#ifndef SPIRV_CROSS_CONSTANT_ID_18
#define SPIRV_CROSS_CONSTANT_ID_18 true
#endif
const bool RUNTIME_CONFIG_HAS_DIRECTIONAL_LIGHTING=SPIRV_CROSS_CONSTANT_ID_18;
#ifndef SPIRV_CROSS_CONSTANT_ID_19
#define SPIRV_CROSS_CONSTANT_ID_19 false
#endif
const bool RUNTIME_CONFIG_HAS_FOG=SPIRV_CROSS_CONSTANT_ID_19;
vec3 _5;
float _6;
bool _7;
uint _10;
int _14;
vec3 _15;
float _16;
vec4 _18;
int _21;
uint _22;
bool _26;
vec3 _27;
int _28;
uint _30;
bool _31;
float _32;
vec3 _33;
float _34;
uvec3 _35;
layout(std140) uniform ObjectUniforms
{
PerRenderableData a[CONFIG_MAX_INSTANCES];
} objectUniforms;
layout(std140) uniform FrameUniforms
{
highp mat4 a;
highp mat4 b;
highp mat4 c;
highp mat4 d;
highp mat4 e[4];
highp mat4 f[4];
highp mat4 g;
highp mat3 h;
highp mat4 i;
highp vec4 j;
highp vec2 k;
highp float l;
highp float m;
highp vec4 n;
highp vec4 o;
highp vec2 p;
highp vec2 q;
float r;
float s;
vec2 t;
highp float u;
highp float v;
highp float w;
highp float x;
float y;
float z;
float az;
float bz;
vec4 cz;
uvec3 dz;
int ez;
vec2 fz;
int gz;
int hz;
int iz;
int jz;
float kz;
float lz;
vec3 mz[9];
highp vec3 nz;
float oz;
vec4 pz;
vec4 qz;
highp vec2 rz;
int sz;
float tz;
highp vec2 uz;
float vz;
float wz;
highp vec4 xz;
int yz;
float zz;
highp vec2 azz;
float bzz;
highp float czz;
float dzz;
uint ezz;
highp vec3 fzz;
highp float gzz;
float hzz;
highp uint izz;
highp float jzz;
highp float kzz;
vec3 lzz;
float mzz;
highp float nzz;
float ozz;
highp float pzz;
highp float qzz;
highp mat3 rzz;
highp vec2 szz;
highp vec2 tzz;
highp mat4 uzz;
highp mat4 vzz;
float wzz;
float xzz;
float yzz;
float zzz;
highp vec4 azzz[4];
int bzzz;
float czzz;
float dzzz;
float ezzz;
highp vec4 fzzz[4];
vec4 gzzz[4];
int hzzz;
int izzz;
int jzzz;
int kzzz;
highp mat4 lzzz;
vec4 mzzz[5];
} frameUniforms;
layout(std140) uniform MaterialParams
{
vec4 a;
float b;
float c;
float d;
vec3 e;
vec3 f;
vec3 g;
float h;
float i;
float j;
float k;
float l;
float m;
float n;
float o;
float p;
float q;
float r;
float s;
float t;
vec3 u;
float v;
vec3 w;
vec3 x;
float y;
highp uint z;
} materialParams;
layout(std140) uniform FroxelsUniforms
{
highp uvec4 a[CONFIG_FROXEL_BUFFER_HEIGHT];
} froxelsUniforms;
layout(std140) uniform FroxelRecordUniforms
{
highp uvec4 a[CONFIG_FROXEL_RECORD_BUFFER_HEIGHT];
} froxelRecordUniforms;
layout(std140) uniform LightsUniforms
{
highp mat4 a[255];
} lightsUniforms;
uniform mediump sampler2DArray materialParams_tride_images_0;
uniform mediump sampler2D sampler0_iblDFG;
uniform mediump samplerCube sampler0_iblSpecular;
uniform mediump samplerCube sampler0_fog;
in vec4 vertex_color;
in highp vec2 vertex_uv01;
in vec3 vertex_worldNormal;
in highp vec4 vertex_worldPosition;
in highp vec4 vertex_position;
flat in highp int instance_index;
layout(location=0) out vec4 fragColor;
highp int object_uniforms_flagsChannels;
vec3 shading_view;
vec3 shading_normal;
float shading_NoV;
vec3 diffuseIrradiance(vec3 n)
{
vec3 _21183;
if (CONFIG_STATIC_TEXTURE_TARGET_WORKAROUND)
{
_21183=textureLod(sampler0_iblSpecular,n,frameUniforms.lz).xyz;
}
else
{
_21183=_27;
}
if (frameUniforms.mz[0].x==65504.0)
{
if (CONFIG_STATIC_TEXTURE_TARGET_WORKAROUND)
{
return _21183;
}
else
{
return textureLod(sampler0_iblSpecular,n,frameUniforms.lz).xyz;
}
}
else
{
vec3 _12360;
if (_2)
{
_12360=frameUniforms.mz[0]+(((frameUniforms.mz[1]*n.y)+(frameUniforms.mz[2]*n.z))+(frameUniforms.mz[3]*n.x));
}
else
{
_12360=frameUniforms.mz[0];
}
vec3 _17595;
if (_3)
{
_17595=_12360+(((((frameUniforms.mz[4]*(n.y*n.x))+(frameUniforms.mz[5]*(n.y*n.z)))+(frameUniforms.mz[6]*(((3.0*n.z)*n.z)-1.0)))+(frameUniforms.mz[7]*(n.z*n.x)))+(frameUniforms.mz[8]*((n.x*n.x)-(n.y*n.y))));
}
else
{
_17595=_12360;
}
return max(_17595,vec3(0.0));
}
}
void evaluateDirectionalLight(MaterialInputs material,PixelParams pixel,inout vec3 color)
{
Light _24628=Light(frameUniforms.pz,frameUniforms.nz,1.0,_33,clamp(dot(shading_normal,frameUniforms.nz),0.0,1.0),_33,_32,_31,_31,_30,_28,frameUniforms.ez & 255);
highp int _8801=_24628.channels;
int mp_copy_8801=_8801;
highp int _18609=object_uniforms_flagsChannels & 255;
int mp_copy_18609=_18609;
if ((mp_copy_8801 & mp_copy_18609)==0)
{
return;
}
if (_24628.NoL<=0.0)
{
return;
}
vec3 _11942=_24628.l;
vec3 _19914=normalize(shading_view+_11942);
float _7358=_24628.NoL;
vec3 _11310=cross(shading_normal,_19914);
float _11765=clamp(dot(shading_normal,_19914),0.0,1.0)*pixel.roughness;
float _11699=min(pixel.roughness/(dot(_11310,_11310)+(_11765*_11765)),453.5);
float _13429=pow(1.0-clamp(dot(_11942,_19914),0.0,1.0),5.0);
color += ((((pixel.diffuseColor*0.31830987)+(((vec3(_13429)+(pixel.f0*(1.0-_13429)))*((_11699*(_11699*0.31830987))*(0.5/max(mix((2.0*_7358)*shading_NoV,_7358+shading_NoV,pixel.roughness),7.7e-06))))*pixel.energyCompensation))*_24628.colorIntensity.xyz)*(((_24628.colorIntensity.w*_24628.attenuation)*_7358)*1.0));
}
void evaluateExtraDirectionalLights(MaterialInputs material,PixelParams pixel,inout vec3 color)
{
highp int _16977=object_uniforms_flagsChannels & 255;
int mp_copy_16977=_16977;
if (_4)
{
return;
}
for (int _21757=0; _21757<frameUniforms.hzzz; _21757++)
{
float _6796=clamp(dot(shading_normal,frameUniforms.fzzz[_21757].xyz),0.0,1.0);
highp int _6581=int(frameUniforms.fzzz[_21757].w);
int mp_copy_6581=_6581;
if ((mp_copy_6581 & mp_copy_16977)!=0)
{
if (_6796>0.0)
{
Light _12054=Light(frameUniforms.gzzz[_21757],frameUniforms.fzzz[_21757].xyz,1.0,_5,_6796,_5,_6,_7,_7,_10,_14,_6581);
vec3 _7825=_12054.l;
vec3 _22449=normalize(shading_view+_7825);
float _9893=_12054.NoL;
vec3 _13845=cross(shading_normal,_22449);
float _7843=clamp(dot(shading_normal,_22449),0.0,1.0)*pixel.roughness;
float _14234=min(pixel.roughness/(dot(_13845,_13845)+(_7843*_7843)),453.5);
float _9507=pow(1.0-clamp(dot(_7825,_22449),0.0,1.0),5.0);
color += ((((pixel.diffuseColor*0.31830987)+(((vec3(_9507)+(pixel.f0*(1.0-_9507)))*((_14234*(_14234*0.31830987))*(0.5/max(mix((2.0*_9893)*shading_NoV,_9893+shading_NoV,pixel.roughness),7.7e-06))))*pixel.energyCompensation))*_12054.colorIntensity.xyz)*(((_12054.colorIntensity.w*_12054.attenuation)*_9893)*1.0));
}
}
}
}
vec4 fog(highp vec3 view,mediump samplerCube fogColorTexture)
{
highp float _8816=length(view);
if (_8816<frameUniforms.gzz)
{
return vec4(0.0);
}
if (_8816>frameUniforms.kzz)
{
return vec4(0.0);
}
highp float _8184=frameUniforms.jzz*view.y;
highp float _8300;
if (abs(_8184)>0.00125)
{
_8300=(frameUniforms.fzz.z-(frameUniforms.fzz.x*exp(frameUniforms.fzz.y-_8184)))/_8184;
}
else
{
_8300=frameUniforms.fzz.z;
}
highp float _9060=exp(-(_8300*max(_8816-frameUniforms.gzz,0.0)));
float mp_copy_9060=_9060;
float _24626=min(1.0-mp_copy_9060,frameUniforms.hzz);
vec3 _20609;
if (frameUniforms.mzz>0.0)
{
highp float _7040=(_8816*frameUniforms.pzz)-frameUniforms.qzz;
float mp_copy_7040=_7040;
highp vec2 _9142=unpackHalf2x16(frameUniforms.izz);
_20609=frameUniforms.lzz*textureLod(fogColorTexture,transpose(mat3(frameUniforms.i[0].xyz,frameUniforms.i[1].xyz,frameUniforms.i[2].xyz))*view,mix(_9142.y,_9142.x,clamp(mp_copy_7040,0.0,1.0))).xyz;
}
else
{
_20609=frameUniforms.lzz;
}
vec3 _8689=_20609*(frameUniforms.kz*_24626);
vec3 _18221;
if (frameUniforms.ozz>0.0)
{
highp float _20402=exp(-(_8300*max(_8816-frameUniforms.nzz,0.0)));
float mp_copy_20402=_20402;
highp float _22594=max(dot(normalize(view),frameUniforms.nz),0.0);
float mp_copy_22594=_22594;
_18221=_8689+((frameUniforms.pz.xyz*frameUniforms.pz.w)*(pow(mp_copy_22594,frameUniforms.ozz)*(1.0-mp_copy_20402)));
}
else
{
_18221=_8689;
}
return vec4(_18221,_24626);
}
void main()
{
object_uniforms_flagsChannels=objectUniforms.a[((objectUniforms.a[0].flagsChannels & 8192)!=0) ? instance_index : 0].flagsChannels;
vec3 _12502=vertex_worldNormal;
highp vec3 hp_copy_12502=_12502;
highp vec3 _10175;
if (P._doubleSided!=0u)
{
highp vec3 _12501;
if (gl_FrontFacing)
{
_12501=_12502;
}
else
{
_12501=-hp_copy_12502;
}
_10175=_12501;
}
else
{
_10175=_12502;
}
highp vec3 _10194;
if (frameUniforms.c[2].w!=0.0)
{
_10194=frameUniforms.b[3].xyz-vertex_worldPosition.xyz;
}
else
{
_10194=frameUniforms.b[2].xyz;
}
shading_view=normalize(_10194);
MaterialInputs _18345=MaterialInputs(vec4(1.0),1.0,0.0,0.5,1.0,vec4(0.0,0.0,0.0,1.0),_15,_16,_16,_16,_16,_16,_16,_16,_15,vec4(0.0),1.0);
shading_normal=normalize(_10175);
float _6437=dot(shading_normal,shading_view);
shading_NoV=max(_6437,0.0001);
highp vec2 _9042=NodeCtx(vertex_uv01,vec2(0.0),vec3(0.0),vec3(0.0,1.0,0.0),vec3(0.0),vec3(0.0,1.0,0.0),0.0).uv0;
float _13406=P.n0_rotation.z;
highp float hp_copy_13406=_13406;
highp float _8403=radians(hp_copy_13406);
highp float _12249=cos(_8403);
highp float _6434=sin(_8403);
vec2 _14192=P.n0_scale.xy;
highp vec2 hp_copy_14192=_14192;
highp vec2 _24220=((mat2(vec2(_12249,-_6434),vec2(_6434,_12249))*((vec2(_9042.x,1.0-_9042.y)-vec2(0.5))-P.n0_translation.xy))/(max(abs(hp_copy_14192),vec2(1e-06))*((step(vec2(0.0),hp_copy_14192)*2.0)-vec2(1.0))))+vec2(0.5);
vec4 _19221=texture(materialParams_tride_images_0,vec3(vec2(_24220.x,1.0-_24220.y),P.n1_layer));
vec3 _24138=_19221.xyz;
vec3 _11003=mix(_24138,vec3(1.0)-_24138,vec3(clamp(P.n1_invert,0.0,1.0)))*P.n1_power;
vec4 _8673=_19221;
_8673.x=_11003.x;
_8673.y=_11003.y;
_8673.z=_11003.z;
vec3 _21101=_8673.xyz*P.n2_brightness;
vec3 _22170=mix(_21101,vec3(1.0)-_21101,vec3(clamp(P.n2_invert,0.0,1.0)));
float _24909=P.n2_hue;
highp float hp_copy_24909=_24909;
float _22327=P.n2_saturation;
highp float hp_copy_22327=_22327;
float _8607=_22170.z;
highp float hp_copy_8607=_8607;
float _13052=_22170.y;
highp float hp_copy_13052=_13052;
highp vec4 _25188=mix(vec4(_22170.zy,-1.0,0.6666667),vec4(_22170.yz,0.0,-0.33333334),vec4(step(hp_copy_8607,hp_copy_13052)));
float _7443=_22170.x;
highp vec4 _24842=mix(vec4(_25188.xyw,_7443),vec4(_7443,_25188.yzx),vec4(step(_25188.x,_7443)));
highp float _20574=_24842.x;
highp float _24742=_24842.w;
highp float _23744=_24842.y;
highp float _23805=_20574-min(_24742,_23744);
highp vec3 _22948=vec3(abs(_24842.z+((_24742-_23744)/((6.0*_23805)+1e-10))),_23805/(_20574+1e-10),_20574);
_22948.x=fract(_22948.x+(0.5*hp_copy_24909));
_22948.y=_22948.y*max(hp_copy_22327,0.0);
highp vec3 _11856=mix(vec3(1.0),clamp(abs(mod(vec3(_22948.x*6.0)+vec3(0.0,4.0,2.0),vec3(6.0))-vec3(3.0))-vec3(1.0),vec3(0.0),vec3(1.0)),vec3(_22948.y))*_22948.z;
vec3 mp_copy_11856=_11856;
vec4 _6830=P.baseColorFactor*vertex_color;
_6830.w=_6830.w*clamp(dot(mix(vec4(P.n4_bg,1.0),vec4(mix(P.n3_c0,P.n3_c1,vec3(clamp((clamp(dot(_8673.xyz,vec3(0.2126,0.7152,0.0722)),0.0,1.0)-P.n3_p0)/max(P.n3_p1-P.n3_p0,1e-06),0.0,1.0))),1.0),vec4(clamp(P.n4_mix,0.0,1.0))).xyz,vec3(0.2126,0.7152,0.0722)),0.0,1.0);
MaterialInputs _18064=MaterialInputs(_6830,P.roughnessFactor,P.metallicFactor,_18345.reflectance,_18345.ambientOcclusion,vec4(max(vec4(mix(_8673.xyz,(((pow(max(mp_copy_11856,vec3(0.0)),vec3(1.0/max(P.n2_gamma,0.01)))-vec3(0.5))*(1.0+P.n2_contrast))+vec3(0.5))*(P.n2_gain*exp2(P.n2_exposure)),vec3(clamp(P.n2_mask,0.0,1.0))),_34).xyz,vec3(0.0))*P.emissiveStrength,0.0),_18345.sheenColor,_18345.sheenRoughness,_18345.iridescence,_18345.iridescenceIor,_18345.iridescenceThickness,_18345.clearCoat,_18345.clearCoatRoughness,_18345.anisotropy,_18345.anisotropyDirection,vec4(_6830.w),_18345.postLightingMixFactor);
MaterialInputs _11530=MaterialInputs(_18064.baseColor,_18064.roughness,_18064.metallic,_18064.reflectance,_18064.ambientOcclusion,_18064.emissive,_18064.sheenColor,_18064.sheenRoughness,_18064.iridescence,_18064.iridescenceIor,_18064.iridescenceThickness,_18064.clearCoat,_18064.clearCoatRoughness,_18064.anisotropy,_18064.anisotropyDirection,_18064.postLightingColor,_18064.postLightingMixFactor);
PixelParams _18065=PixelParams(_15,_16,_15,_16,_15,_15);
float _22092=1.0-_11530.metallic;
PixelParams _7084=PixelParams(_11530.baseColor.xyz*_22092,_18065.perceptualRoughness,(_11530.baseColor.xyz*_11530.metallic)+vec3(((0.16*_11530.reflectance)*_11530.reflectance)*_22092),_18065.roughness,_18065.dfg,_18065.energyCompensation);
float _16744=clamp(_11530.roughness,0.089,1.0);
PixelParams _15733=PixelParams(_7084.diffuseColor,_16744,_7084.f0,_16744*_16744,_7084.dfg,_7084.energyCompensation);
highp float _24661=_15733.perceptualRoughness;
highp vec3 _21855=_15733.f0;
vec3 mp_copy_21855=_21855;
vec3 _8360=textureLod(sampler0_iblDFG,vec2(shading_NoV,_24661),0.0).xyz;
PixelParams _18307=PixelParams(_15733.diffuseColor,_24661,_21855,_15733.roughness,_8360,vec3(1.0)+(mp_copy_21855*((1.0/_8360.y)-1.0)));
vec3 _16605=_18307.dfg;
vec3 _12618=_18307.f0;
vec3 _9312=mix(_16605.xxx,_16605.yyy,_12618);
float _9667=_18307.roughness;
float _22962=_18307.perceptualRoughness;
vec3 _23006=_18307.energyCompensation;
vec3 _17549=_18307.diffuseColor;
vec3 _10943=vec3(0.0)+(((((_9312*textureLod(sampler0_iblSpecular,mix((shading_normal*(2.0*_6437))-shading_view,shading_normal,vec3(_9667*_9667)),(frameUniforms.lz*_22962)*(2.0-_22962)).xyz)*_23006)*1.0)*frameUniforms.kz)+(((_17549*diffuseIrradiance(shading_normal))*((vec3(1.0)-_9312)*min(_11530.ambientOcclusion,1.0)))*frameUniforms.kz));
vec3 _12885;
if (RUNTIME_CONFIG_HAS_DIRECTIONAL_LIGHTING)
{
vec3 _16409=_10943;
evaluateDirectionalLight(_11530,_18307,_16409);
vec3 _16446=_16409;
evaluateExtraDirectionalLights(_11530,_18307,_16446);
_12885=_16446;
}
else
{
_12885=_10943;
}
vec3 _19321;
if (RUNTIME_CONFIG_HAS_DYNAMIC_LIGHTING)
{
highp vec3 _11399=vec3((vertex_position.xy*(0.5/vertex_position.w))+vec2(0.5),gl_FragCoord.z);
highp uvec2 _10795=uvec2(_11399.xy*frameUniforms.fz);
uvec3 _23729;
_23729.x=_10795.x;
_23729.y=_10795.y;
highp float _20154=log2((frameUniforms.cz.x*_11399.z)+frameUniforms.cz.y)*frameUniforms.cz.z;
float mp_copy_20154=_20154;
_23729.z=uint(clamp(mp_copy_20154+frameUniforms.cz.w,0.0,frameUniforms.cz.w-1.0));
uint _9690=((_23729.x*frameUniforms.dz.x)+(_23729.y*frameUniforms.dz.y))+(_23729.z*frameUniforms.dz.z);
uint _14939=_9690 & 3u;
highp uvec4 _23854=froxelsUniforms.a[_9690 >> 2u];
FroxelParams _21682=FroxelParams(_23854[_14939] >> 16u,_23854[_14939] & 255u);
highp uint _9375=_21682.recordOffset;
uint mp_copy_9375=_9375;
highp uint _16146=_21682.count;
uint mp_copy_16146=_16146;
uint _24286=mp_copy_9375+mp_copy_16146;
highp int _16320=object_uniforms_flagsChannels & 255;
int mp_copy_16320=_16320;
vec3 _15803;
vec4 _16305;
_16305=_18;
_15803=_12885;
vec4 _13440;
vec3 _14382;
uint _22663;
uint _13136;
for (uint _9999=_9375; _9999<_24286; _13136=_22663,_16305=_13440,_15803=_14382,_9999++)
{
highp uvec4 _20506=froxelRecordUniforms.a[_9999 >> 4u];
highp uint _9331=(_20506[(_9999 >> 2u) & 3u] >> ((_9999 & 3u)*8u)) & 255u;
highp uint _14031=floatBitsToUint(lightsUniforms.a[_9331][3].z);
highp vec3 _6929=lightsUniforms.a[_9331][0].xyz-vertex_worldPosition.xyz;
vec3 _17220=vec4(unpackHalf2x16(floatBitsToUint(lightsUniforms.a[_9331][2].x)),unpackHalf2x16(floatBitsToUint(lightsUniforms.a[_9331][2].y)).x,_34).xyz;
vec4 _18905=_16305;
_18905.x=_17220.x;
_18905.y=_17220.y;
_18905.z=_17220.z;
_13440=_18905;
_13440.w=lightsUniforms.a[_9331][3].y*frameUniforms.x;
highp vec3 _10785=normalize(_6929);
highp float _12966=lightsUniforms.a[_9331][0].w;
float mp_copy_12966=_12966;
highp float _21180=dot(_6929,_6929);
float mp_copy_21180=_21180;
float _8603=mp_copy_21180*mp_copy_12966;
float _18919=clamp(1.0-(_8603*_8603),0.0,1.0);
highp vec3 _12746=vertex_worldPosition.xyz-frameUniforms.b[3].xyz;
highp float _23049=(_18919*_18919)*clamp(frameUniforms.azz.x-(dot(_12746,_12746)*frameUniforms.azz.y),0.0,1.0);
float mp_copy_23049=_23049;
float _8575=mp_copy_23049/max(mp_copy_21180,0.0001);
float _10001;
if (RUNTIME_CONFIG_HAS_DYNAMIC_LIGHTING)
{
highp uint _6571=_14031 & 1u;
float _12503;
if (_6571==1u)
{
highp float _11056=clamp((dot(-lightsUniforms.a[_9331][1].xyz,_10785)*lightsUniforms.a[_9331][2].zw.x)+lightsUniforms.a[_9331][2].zw.y,0.0,1.0);
float mp_copy_11056=_11056;
_12503=_8575*(mp_copy_11056*mp_copy_11056);
}
else
{
_12503=_8575;
}
_10001=_12503;
_22663=_6571;
}
else
{
_10001=_8575;
_22663=_13136;
}
Light _8489=Light(_13440,_10785,_10001,lightsUniforms.a[_9331][0].xyz,clamp(dot(shading_normal,_10785),0.0,1.0),lightsUniforms.a[_9331][1].xyz,_16,_26,(_14031 & 16u)!=0u,_22663,_21,int(floatBitsToUint(lightsUniforms.a[_9331][3].w)));
highp int _22583=_8489.channels;
int mp_copy_22583=_22583;
if ((mp_copy_22583 & mp_copy_16320)==0)
{
_14382=_15803;
continue;
}
bool _16721=_8489.NoL<=0.0;
bool _12886;
if (!_16721)
{
_12886=_8489.attenuation<=0.0;
}
else
{
_12886=_16721;
}
if (_12886)
{
_14382=_15803;
continue;
}
vec3 _14429=_8489.l;
vec3 _22401=normalize(shading_view+_14429);
float _9845=_8489.NoL;
vec3 _6793=cross(shading_normal,_22401);
float _14252=clamp(dot(shading_normal,_22401),0.0,1.0)*_9667;
float _14186=min(_9667/(dot(_6793,_6793)+(_14252*_14252)),453.5);
float _9459=pow(1.0-clamp(dot(_14429,_22401),0.0,1.0),5.0);
_14382=_15803+((((_17549*0.31830987)+(((vec3(_9459)+(_12618*(1.0-_9459)))*((_14186*(_14186*0.31830987))*(0.5/max(mix((2.0*_9845)*shading_NoV,_9845+shading_NoV,_9667),7.7e-06))))*_23006))*_8489.colorIntensity.xyz)*(((_8489.colorIntensity.w*_8489.attenuation)*_9845)*1.0));
}
vec3 _12505;
if (CONFIG_DEBUG_FROXEL_VISUALIZATION)
{
bool _23808=_16146>0u;
bool _12887;
if (_23808)
{
_12887=frameUniforms.gz!=0;
}
else
{
_12887=_23808;
}
vec3 _12504;
if (_12887)
{
_12504=mix(_15803,_1899[clamp(mp_copy_16146,0u,16u)],vec3(0.8));
}
else
{
_12504=_15803;
}
_12505=_12504;
}
else
{
_12505=_15803;
}
_19321=_12505;
}
else
{
_19321=_12885;
}
vec4 _11053=vec4(_19321,1.0);
highp vec3 _23845=_11530.emissive.xyz*mix(1.0,frameUniforms.x,_11530.emissive.w);
vec3 mp_copy_23845=_23845;
vec3 _24591=_11053.xyz+mp_copy_23845;
vec4 _20488=_11053;
_20488.x=_24591.x;
_20488.y=_24591.y;
_20488.z=_24591.z;
vec3 _16143=min(_20488.xyz,vec3(65504.0));
vec4 _23929=_20488;
_23929.x=_16143.x;
_23929.y=_16143.y;
_23929.z=_16143.z;
fragColor=_23929;
fragColor=mix(fragColor,fragColor*_11530.postLightingColor,vec4(_11530.postLightingMixFactor));
if (RUNTIME_CONFIG_HAS_FOG)
{
highp vec3 param=frameUniforms.rzz*(vertex_worldPosition.xyz-frameUniforms.b[3].xyz);
vec4 _14223=fog(param,sampler0_fog);
_14223.x=0.0;
_14223.y=0.0;
_14223.z=0.0;
vec4 _18588=fragColor;
vec3 _8269=(_18588.xyz*(1.0-_14223.w))+_14223.xyz;
fragColor.x=_8269.x;
fragColor.y=_8269.y;
fragColor.z=_8269.z;
}
}