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
float iridescence;
float iridescenceIor;
float iridescenceThickness;
float clearCoat;
float clearCoatRoughness;
float anisotropy;
vec3 anisotropyDirection;
float thickness;
float subsurfacePower;
vec3 subsurfaceColor;
};
struct PixelParams
{
vec3 diffuseColor;
float perceptualRoughness;
vec3 f0;
float roughness;
vec3 dfg;
vec3 energyCompensation;
float thickness;
vec3 subsurfaceColor;
float subsurfacePower;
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
struct SSAOInterpolationCache
{
highp vec4 weights;
highp vec2 uv;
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
const vec3 _2280[17]=vec3[](vec3(0.0),vec3(0.0,0.0,0.1647),vec3(0.0,0.0,0.3647),vec3(0.0,0.0,0.6647),vec3(0.0,0.0,0.9647),vec3(0.0,0.9255,0.9255),vec3(0.0,0.5647,0.0),vec3(0.0,0.7843,0.0),vec3(1.0,1.0,0.0),vec3(0.90588,0.75294,0.0),vec3(1.0,0.5647,0.0),vec3(1.0,0.0,0.0),vec3(0.8392,0.0,0.0),vec3(1.0,0.0,1.0),vec3(0.6,0.3333,0.7882),vec3(1.0),vec3(1.0));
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
uint _14;
int _15;
vec3 _16;
float _21;
vec4 _26;
int _27;
uint _28;
bool _30;
vec4 _31;
vec3 _32;
int _33;
uint _34;
bool _35;
float _36;
vec3 _37;
uvec3 _38;
float _39;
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
float f;
float g;
vec3 h;
float i;
vec3 j;
float k;
vec3 l;
highp uint m;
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
uniform mediump sampler2DArray sampler0_ssao;
uniform mediump sampler2D sampler0_iblDFG;
uniform mediump samplerCube sampler0_iblSpecular;
uniform mediump samplerCube sampler0_fog;
in vec4 vertex_color;
in vec3 vertex_worldNormal;
in highp vec4 vertex_worldPosition;
in highp vec4 vertex_position;
flat in highp int instance_index;
layout(location=0) out vec4 fragColor;
highp int object_uniforms_flagsChannels;
highp vec3 shading_position;
float shading_NoV;
vec3 shading_view;
vec3 shading_normal;
float evaluateSSAO(inout SSAOInterpolationCache cache)
{
if (frameUniforms.az<0.0)
{
return 1.0;
}
if (frameUniforms.az>0.0)
{
highp vec2 _24845=cache.uv;
highp vec3 _15006=vec3(_24845,0.0);
highp ivec2 _18591=textureSize(sampler0_ssao,0).xy;
highp ivec2 _14044=ivec2(floor((_15006.xy*vec2(_18591))-vec2(0.5)));
highp ivec2 _16059=_18591-ivec2(1);
highp int _14362=int(_15006.z);
vec3 _22088=texelFetch(sampler0_ssao,ivec3(clamp(_14044+ivec2(0,1),ivec2(0),_16059),_14362),0).xyz;
vec3 _22089=texelFetch(sampler0_ssao,ivec3(clamp(_14044+ivec2(1),ivec2(0),_16059),_14362),0).xyz;
vec3 _22090=texelFetch(sampler0_ssao,ivec3(clamp(_14044+ivec2(1,0),ivec2(0),_16059),_14362),0).xyz;
vec3 _18628=texelFetch(sampler0_ssao,ivec3(clamp(_14044,ivec2(0),_16059),_14362),0).xyz;
vec4 _15041=vec4(_22088.y,_22089.y,_22090.y,_18628.y);
vec4 _15042=vec4(_22088.z,_22089.z,_22090.z,_18628.z);
vec2 _16028=vec2(_15041.x,_15042.x);
vec4 _20683;
_20683.x=(_16028.x*0.99610895)+(_16028.y*0.0038910506);
vec2 _16029=vec2(_15041.y,_15042.y);
_20683.y=(_16029.x*0.99610895)+(_16029.y*0.0038910506);
vec2 _16030=vec2(_15041.z,_15042.z);
_20683.z=(_16030.x*0.99610895)+(_16030.y*0.0038910506);
vec2 _16031=vec2(_15041.w,_15042.w);
_20683.w=(_16031.x*0.99610895)+(_16031.y*0.0038910506);
highp vec4 _17027=_20683*(-frameUniforms.w);
vec4 mp_copy_17027=_17027;
highp vec2 _24905=fract((cache.uv*vec2(vec3(textureSize(sampler0_ssao,0)).xy))-vec2(0.5));
float _13003=_24905.x;
float _14191=1.0-_13003;
float _9749=_24905.y;
vec4 _13671;
_13671.x=_14191*_9749;
_13671.y=_13003*_9749;
float _10729=1.0-_9749;
_13671.z=_13003*_10729;
_13671.w=_14191*_10729;
vec4 _21788=(vec4(dot(vec3(frameUniforms.a[0].z,frameUniforms.a[1].z,frameUniforms.a[2].z),shading_position)+frameUniforms.a[3].z)-mp_copy_17027)*frameUniforms.az;
highp vec4 hp_copy_21788=_21788;
highp vec4 _11419=max(vec4(6.1035156e-05),vec4(1.0)-(hp_copy_21788*hp_copy_21788))*_13671;
cache.weights=_11419/vec4(((_11419.x+_11419.y)+_11419.z)+_11419.w);
return dot(vec4(_22088.x,_22089.x,_22090.x,_18628.x),cache.weights);
}
else
{
return textureLod(sampler0_ssao,vec3(cache.uv,0.0),0.0).x;
}
}
float sphericalCapsIntersection(float cosCap1,float cosCap2,float cosDistance)
{
float _8697=(((-0.1565827)*cosCap1)+1.570796)*sqrt(1.0-cosCap1);
float _6402=(((-0.1565827)*cosCap2)+1.570796)*sqrt(1.0-cosCap2);
float _25129=abs(cosDistance);
float _7617=(((-0.1565827)*_25129)+1.570796)*sqrt(1.0-_25129);
float _20331;
if (cosDistance>=0.0)
{
_20331=_7617;
}
else
{
_20331=3.1415927-_7617;
}
float _6559;
if (min(_8697,_6402)<=(max(_8697,_6402)-_20331))
{
return 1.0-max(cosCap1,cosCap2);
}
else
{
_6559=_8697+_6402;
if (_6559<=_20331)
{
return 0.0;
}
}
float _18618=abs(_8697-_6402);
float _11867=1.0-clamp((_20331-_18618)/max(_6559-_18618,0.0001),0.0,1.0);
return ((_11867*_11867)*(((-2.0)*_11867)+3.0))*(1.0-max(cosCap1,cosCap2));
}
vec3 diffuseIrradiance(vec3 n)
{
vec3 _19509;
if (CONFIG_STATIC_TEXTURE_TARGET_WORKAROUND)
{
_19509=textureLod(sampler0_iblSpecular,n,frameUniforms.lz).xyz;
}
else
{
_19509=_32;
}
if (frameUniforms.mz[0].x==65504.0)
{
if (CONFIG_STATIC_TEXTURE_TARGET_WORKAROUND)
{
return _19509;
}
else
{
return textureLod(sampler0_iblSpecular,n,frameUniforms.lz).xyz;
}
}
else
{
vec3 _10685;
if (_2)
{
_10685=frameUniforms.mz[0]+(((frameUniforms.mz[1]*n.y)+(frameUniforms.mz[2]*n.z))+(frameUniforms.mz[3]*n.x));
}
else
{
_10685=frameUniforms.mz[0];
}
vec3 _15921;
if (_3)
{
_15921=_10685+(((((frameUniforms.mz[4]*(n.y*n.x))+(frameUniforms.mz[5]*(n.y*n.z)))+(frameUniforms.mz[6]*(((3.0*n.z)*n.z)-1.0)))+(frameUniforms.mz[7]*(n.z*n.x)))+(frameUniforms.mz[8]*((n.x*n.x)-(n.y*n.y))));
}
else
{
_15921=_10685;
}
return max(_15921,vec3(0.0));
}
}
void evaluateDirectionalLight(MaterialInputs material,PixelParams pixel,inout vec3 color)
{
Light _22574=Light(frameUniforms.pz,frameUniforms.nz,1.0,_37,clamp(dot(shading_normal,frameUniforms.nz),0.0,1.0),_37,_36,_35,_35,_34,_33,frameUniforms.ez & 255);
highp int _10023=_22574.channels;
int mp_copy_10023=_10023;
highp int _16935=object_uniforms_flagsChannels & 255;
int mp_copy_16935=_16935;
if ((mp_copy_10023 & mp_copy_16935)==0)
{
return;
}
float _17914=_22574.NoL;
vec3 _10512=_22574.l;
float _12979=1.0-pixel.thickness;
vec3 _10516=pixel.subsurfaceColor*((mix(((_17914*pixel.thickness)+_12979)*0.5,1.0,exp2((clamp(dot(shading_view,-_10512),0.0,1.0)-1.0)*pixel.subsurfacePower))*_12979)*0.31830987);
vec3 _15122;
if (_17914>0.0)
{
vec3 _16299=normalize(shading_view+_10512);
vec3 _9636=cross(shading_normal,_16299);
float _10091=clamp(dot(shading_normal,_16299),0.0,1.0)*pixel.roughness;
float _16482=min(pixel.roughness/(dot(_9636,_9636)+(_10091*_10091)),453.5);
float _21982=pow(1.0-clamp(dot(_10512,_16299),0.0,1.0),5.0);
_15122=_10516+((mix(_10516,pixel.diffuseColor*0.31830987,vec3(1.0))+(((vec3(_21982)+(pixel.f0*(1.0-_21982)))*((_16482*(_16482*0.31830987))*(0.5/max(mix((2.0*_17914)*shading_NoV,_17914+shading_NoV,pixel.roughness),7.7e-06))))*pixel.energyCompensation))*(_17914*1.0));
}
else
{
_15122=_10516;
}
color += ((_15122*_22574.colorIntensity.xyz)*(_22574.colorIntensity.w*_22574.attenuation));
}
void evaluateExtraDirectionalLights(MaterialInputs material,PixelParams pixel,inout vec3 color)
{
highp int _15303=object_uniforms_flagsChannels & 255;
int mp_copy_15303=_15303;
if (_4)
{
return;
}
for (int _20083=0; _20083<frameUniforms.hzzz; _20083++)
{
highp int _23978=int(frameUniforms.fzzz[_20083].w);
int mp_copy_23978=_23978;
if ((mp_copy_23978 & mp_copy_15303)!=0)
{
Light _6540=Light(frameUniforms.gzzz[_20083],frameUniforms.fzzz[_20083].xyz,1.0,_5,clamp(dot(shading_normal,frameUniforms.fzzz[_20083].xyz),0.0,1.0),_5,_6,_7,_7,_14,_15,_23978);
float _14321=_6540.NoL;
vec3 _13047=_6540.l;
float _15514=1.0-pixel.thickness;
vec3 _6594=pixel.subsurfaceColor*((mix(((_14321*pixel.thickness)+_15514)*0.5,1.0,exp2((clamp(dot(shading_view,-_13047),0.0,1.0)-1.0)*pixel.subsurfacePower))*_15514)*0.31830987);
vec3 _17657;
if (_14321>0.0)
{
vec3 _18832=normalize(shading_view+_13047);
vec3 _12171=cross(shading_normal,_18832);
float _12626=clamp(dot(shading_normal,_18832),0.0,1.0)*pixel.roughness;
float _12560=min(pixel.roughness/(dot(_12171,_12171)+(_12626*_12626)),453.5);
float _24517=pow(1.0-clamp(dot(_13047,_18832),0.0,1.0),5.0);
_17657=_6594+((mix(_6594,pixel.diffuseColor*0.31830987,vec3(1.0))+(((vec3(_24517)+(pixel.f0*(1.0-_24517)))*((_12560*(_12560*0.31830987))*(0.5/max(mix((2.0*_14321)*shading_NoV,_14321+shading_NoV,pixel.roughness),7.7e-06))))*pixel.energyCompensation))*(_14321*1.0));
}
else
{
_17657=_6594;
}
color += ((_17657*_6540.colorIntensity.xyz)*(_6540.colorIntensity.w*_6540.attenuation));
}
}
}
vec4 fog(highp vec3 view,mediump samplerCube fogColorTexture)
{
highp float _6568=length(view);
if (_6568<frameUniforms.gzz)
{
return vec4(0.0);
}
if (_6568>frameUniforms.kzz)
{
return vec4(0.0);
}
highp float _25007=frameUniforms.jzz*view.y;
highp float _25123;
if (abs(_25007)>0.00125)
{
_25123=(frameUniforms.fzz.z-(frameUniforms.fzz.x*exp(frameUniforms.fzz.y-_25007)))/_25007;
}
else
{
_25123=frameUniforms.fzz.z;
}
highp float _6812=exp(-(_25123*max(_6568-frameUniforms.gzz,0.0)));
float mp_copy_6812=_6812;
float _9764=min(1.0-mp_copy_6812,frameUniforms.hzz);
vec3 _18361;
if (frameUniforms.mzz>0.0)
{
highp float _23863=(_6568*frameUniforms.pzz)-frameUniforms.qzz;
float mp_copy_23863=_23863;
highp vec2 _6894=unpackHalf2x16(frameUniforms.izz);
_18361=frameUniforms.lzz*textureLod(fogColorTexture,transpose(mat3(frameUniforms.i[0].xyz,frameUniforms.i[1].xyz,frameUniforms.i[2].xyz))*view,mix(_6894.y,_6894.x,clamp(mp_copy_23863,0.0,1.0))).xyz;
}
else
{
_18361=frameUniforms.lzz;
}
vec3 _6441=_18361*(frameUniforms.kz*_9764);
vec3 _15973;
if (frameUniforms.ozz>0.0)
{
highp float _18154=exp(-(_25123*max(_6568-frameUniforms.nzz,0.0)));
float mp_copy_18154=_18154;
highp float _20346=max(dot(normalize(view),frameUniforms.nz),0.0);
float mp_copy_20346=_20346;
_15973=_6441+((frameUniforms.pz.xyz*frameUniforms.pz.w)*(pow(mp_copy_20346,frameUniforms.ozz)*(1.0-mp_copy_18154)));
}
else
{
_15973=_6441;
}
return vec4(_15973,_9764);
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
shading_position=vertex_worldPosition.xyz;
highp vec3 _10194;
if (frameUniforms.c[2].w!=0.0)
{
_10194=frameUniforms.b[3].xyz-shading_position;
}
else
{
_10194=frameUniforms.b[2].xyz;
}
shading_view=normalize(_10194);
MaterialInputs _18345=MaterialInputs(vec4(1.0),1.0,0.0,0.5,1.0,vec4(0.0,0.0,0.0,1.0),_21,_21,_21,_21,_21,_21,_16,0.5,12.234,vec3(1.0));
shading_normal=normalize(_10175);
float _6437=dot(shading_normal,shading_view);
vec3 _14577=(shading_normal*(2.0*_6437))-shading_view;
shading_NoV=max(_6437,0.0001);
vec4 _7599=P.baseColorFactor*vertex_color;
float _21545=1.0-clamp(P.diffuseTransmission,0.0,1.0);
MaterialInputs _18064=MaterialInputs(vec4(_7599.xyz*_21545,_7599.w),P.roughnessFactor,P.metallicFactor,_18345.reflectance,_18345.ambientOcclusion,vec4((max(vec4(mix(P.n0_c0,P.n0_c1,vec3(clamp((0.0-P.n0_p0)/max(P.n0_p1-P.n0_p0,1e-06),0.0,1.0))),1.0).xyz,vec3(0.0))*P.emissiveStrength)+(P.rimColor*pow(max(1.0-shading_NoV,0.0),max(P.rimPower,0.001))),0.0),_18345.iridescence,_18345.iridescenceIor,_18345.iridescenceThickness,_18345.clearCoat,_18345.clearCoatRoughness,_18345.anisotropy,_18345.anisotropyDirection,_21545,12.234,P.diffuseTransmissionColor);
MaterialInputs _11531=MaterialInputs(_18064.baseColor,_18064.roughness,_18064.metallic,_18064.reflectance,_18064.ambientOcclusion,_18064.emissive,_18064.iridescence,_18064.iridescenceIor,_18064.iridescenceThickness,_18064.clearCoat,_18064.clearCoatRoughness,_18064.anisotropy,_18064.anisotropyDirection,_18064.thickness,_18064.subsurfacePower,_18064.subsurfaceColor);
PixelParams _18065=PixelParams(_16,_21,_16,_21,_16,_16,_21,_16,_21);
float _23531=_11531.metallic;
vec3 _12059=_11531.baseColor.xyz;
float _22092=1.0-_23531;
float _18492=_11531.reflectance;
PixelParams _7084=PixelParams(_12059*_22092,_18065.perceptualRoughness,(_12059*_23531)+vec3(((0.16*_18492)*_18492)*_22092),_18065.roughness,_18065.dfg,_18065.energyCompensation,_18065.thickness,_18065.subsurfaceColor,_18065.subsurfacePower);
float _16744=clamp(_11531.roughness,0.089,1.0);
PixelParams _15733=PixelParams(_7084.diffuseColor,_16744,_7084.f0,_16744*_16744,_7084.dfg,_7084.energyCompensation,_7084.thickness,_7084.subsurfaceColor,_7084.subsurfacePower);
PixelParams _14047=PixelParams(_15733.diffuseColor,_15733.perceptualRoughness,_15733.f0,_15733.roughness,_15733.dfg,_15733.energyCompensation,clamp(_11531.thickness,0.0,1.0),_11531.subsurfaceColor,_11531.subsurfacePower);
highp float _24662=_14047.perceptualRoughness;
highp vec3 _22266=_14047.f0;
vec3 mp_copy_22266=_22266;
vec3 _8360=textureLod(sampler0_iblDFG,vec2(shading_NoV,_24662),0.0).xyz;
PixelParams _20733=PixelParams(_14047.diffuseColor,_24662,_22266,_14047.roughness,_8360,vec3(1.0)+(mp_copy_22266*((1.0/_8360.y)-1.0)),_14047.thickness,_14047.subsurfaceColor,_14047.subsurfacePower);
highp vec3 _11703=vec3((vertex_position.xy*(0.5/vertex_position.w))+vec2(0.5),gl_FragCoord.z);
highp vec2 _7147=_11703.xy;
vec3 _6392=_20733.dfg;
vec3 _12618=_20733.f0;
vec3 _9312=mix(_6392.xxx,_6392.yyy,_12618);
float _9667=_20733.roughness;
float _11453=_9667*_9667;
float _22962=_20733.perceptualRoughness;
vec3 _22987=_20733.energyCompensation;
SSAOInterpolationCache _16412=SSAOInterpolationCache(_26,_7147);
float _7385=evaluateSSAO(_16412);
float _10763=min(_11531.ambientOcclusion,_7385);
float _8388;
if (frameUniforms.bz>0.0)
{
vec3 _9718;
if (frameUniforms.az>0.0)
{
highp vec3 _11323=vec3(_16412.uv,1.0);
highp ivec2 _21365=textureSize(sampler0_ssao,0).xy;
highp ivec2 _16818=ivec2(floor((_11323.xy*vec2(_21365))-vec2(0.5)));
highp ivec2 _18833=_21365-ivec2(1);
highp int _17136=int(_11323.z);
vec3 _24862=texelFetch(sampler0_ssao,ivec3(clamp(_16818+ivec2(0,1),ivec2(0),_18833),_17136),0).xyz;
vec3 _24863=texelFetch(sampler0_ssao,ivec3(clamp(_16818+ivec2(1),ivec2(0),_18833),_17136),0).xyz;
vec3 _24864=texelFetch(sampler0_ssao,ivec3(clamp(_16818+ivec2(1,0),ivec2(0),_18833),_17136),0).xyz;
vec3 _21402=texelFetch(sampler0_ssao,ivec3(clamp(_16818,ivec2(0),_18833),_17136),0).xyz;
vec3 _9815;
_9815.x=dot(vec4(_24862.x,_24863.x,_24864.x,_21402.x),_16412.weights);
_9815.y=dot(vec4(_24862.y,_24863.y,_24864.y,_21402.y),_16412.weights);
_9815.z=dot(vec4(_24862.z,_24863.z,_24864.z,_21402.z),_16412.weights);
_9718=_9815;
}
else
{
_9718=textureLod(sampler0_ssao,vec3(_16412.uv,1.0),0.0).xyz;
}
float _16716=exp2((-3.321928)*_11453);
float _16409=sqrt(1.0-_10763);
float _16410=_16716;
float _16411=dot(normalize((_9718*2.0)-vec3(1.0)),_14577);
_8388=min(1.0,mix(1.0,sphericalCapsIntersection(_16409,_16410,_16411)/(1.0-_16716),smoothstep(0.01,0.09,_9667)));
}
else
{
_8388=1.0;
}
vec3 _16423=diffuseIrradiance(shading_normal);
vec3 _17549=_20733.diffuseColor;
float _11963=_20733.thickness;
float _6476=1.0-_11963;
vec3 _8064=_20733.subsurfaceColor;
vec3 _10943=vec3(0.0)+(((((_9312*textureLod(sampler0_iblSpecular,mix(_14577,shading_normal,vec3(_11453)),(frameUniforms.lz*_22962)*(2.0-_22962)).xyz)*_22987)*_8388)*frameUniforms.kz)+((((_17549*_16423)*((vec3(1.0)-_9312)*_10763))+((_8064*(_16423+textureLod(sampler0_iblSpecular,-shading_view,(frameUniforms.lz*_9667)+(1.0+_11963)).xyz))*(_6476/6.2831855)))*frameUniforms.kz));
vec3 _12885;
if (RUNTIME_CONFIG_HAS_DIRECTIONAL_LIGHTING)
{
vec3 _16413=_10943;
evaluateDirectionalLight(_11531,_20733,_16413);
vec3 _16446=_16413;
evaluateExtraDirectionalLights(_11531,_20733,_16446);
_12885=_16446;
}
else
{
_12885=_10943;
}
vec3 _19321;
if (RUNTIME_CONFIG_HAS_DYNAMIC_LIGHTING)
{
highp uvec2 _10795=uvec2(_7147*frameUniforms.fz);
uvec3 _23729;
_23729.x=_10795.x;
_23729.y=_10795.y;
highp float _20154=log2((frameUniforms.cz.x*_11703.z)+frameUniforms.cz.y)*frameUniforms.cz.z;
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
_16305=_26;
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
highp vec3 _10704=lightsUniforms.a[_9331][0].xyz-shading_position;
vec3 _17220=vec4(unpackHalf2x16(floatBitsToUint(lightsUniforms.a[_9331][2].x)),unpackHalf2x16(floatBitsToUint(lightsUniforms.a[_9331][2].y)).x,_39).xyz;
vec4 _18905=_16305;
_18905.x=_17220.x;
_18905.y=_17220.y;
_18905.z=_17220.z;
_13440=_18905;
_13440.w=lightsUniforms.a[_9331][3].y*frameUniforms.x;
highp vec3 _10785=normalize(_10704);
highp float _12966=lightsUniforms.a[_9331][0].w;
float mp_copy_12966=_12966;
highp float _21180=dot(_10704,_10704);
float mp_copy_21180=_21180;
float _8603=mp_copy_21180*mp_copy_12966;
float _18843=clamp(1.0-(_8603*_8603),0.0,1.0);
highp vec3 _12746=shading_position-frameUniforms.b[3].xyz;
highp float _23049=(_18843*_18843)*clamp(frameUniforms.azz.x-(dot(_12746,_12746)*frameUniforms.azz.y),0.0,1.0);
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
Light _10731=Light(_13440,_10785,_10001,lightsUniforms.a[_9331][0].xyz,clamp(dot(shading_normal,_10785),0.0,1.0),lightsUniforms.a[_9331][1].xyz,_21,_30,(_14031 & 16u)!=0u,_22663,_27,int(floatBitsToUint(lightsUniforms.a[_9331][3].w)));
highp int _13644=_10731.channels;
int mp_copy_13644=_13644;
if ((mp_copy_13644 & mp_copy_16320)==0)
{
_14382=_15803;
continue;
}
float _18849=_10731.NoL;
vec3 _14673=_10731.l;
vec3 _17873=_8064*((mix(((_18849*_11963)+_6476)*0.5,1.0,exp2((clamp(dot(shading_view,-_14673),0.0,1.0)-1.0)*_20733.subsurfacePower))*_6476)*0.31830987);
vec3 _19283;
if (_18849>0.0)
{
vec3 _20458=normalize(shading_view+_14673);
vec3 _6793=cross(shading_normal,_20458);
float _14252=clamp(dot(shading_normal,_20458),0.0,1.0)*_9667;
float _14186=min(_9667/(dot(_6793,_6793)+(_14252*_14252)),453.5);
float _9459=pow(1.0-clamp(dot(_14673,_20458),0.0,1.0),5.0);
_19283=_17873+((mix(_17873,_17549*0.31830987,vec3(1.0))+(((vec3(_9459)+(_12618*(1.0-_9459)))*((_14186*(_14186*0.31830987))*(0.5/max(mix((2.0*_18849)*shading_NoV,_18849+shading_NoV,_9667),7.7e-06))))*_22987))*(_18849*1.0));
}
else
{
_19283=_17873;
}
_14382=_15803+((_19283*_10731.colorIntensity.xyz)*(_10731.colorIntensity.w*_10731.attenuation));
}
vec3 _12505;
if (CONFIG_DEBUG_FROXEL_VISUALIZATION)
{
bool _23808=_16146>0u;
bool _12886;
if (_23808)
{
_12886=frameUniforms.gz!=0;
}
else
{
_12886=_23808;
}
vec3 _12504;
if (_12886)
{
_12504=mix(_15803,_2280[clamp(mp_copy_16146,0u,16u)],vec3(0.8));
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
vec4 _12258=_11531.emissive;
highp vec3 _23845=_12258.xyz*mix(1.0,frameUniforms.x,_12258.w);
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
if (RUNTIME_CONFIG_HAS_FOG)
{
highp vec3 param=frameUniforms.rzz*(shading_position-frameUniforms.b[3].xyz);
vec4 _17799=fog(param,sampler0_fog);
vec4 _15740=fragColor;
vec3 _8269=(_15740.xyz*(1.0-_17799.w))+_17799.xyz;
fragColor.x=_8269.x;
fragColor.y=_8269.y;
fragColor.z=_8269.z;
}
}