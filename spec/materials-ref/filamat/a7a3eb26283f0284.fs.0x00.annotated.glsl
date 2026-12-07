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
vec3 normal;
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
const vec3 _2629[17]=vec3[](vec3(0.0),vec3(0.0,0.0,0.1647),vec3(0.0,0.0,0.3647),vec3(0.0,0.0,0.6647),vec3(0.0,0.0,0.9647),vec3(0.0,0.9255,0.9255),vec3(0.0,0.5647,0.0),vec3(0.0,0.7843,0.0),vec3(1.0,1.0,0.0),vec3(0.90588,0.75294,0.0),vec3(1.0,0.5647,0.0),vec3(1.0,0.0,0.0),vec3(0.8392,0.0,0.0),vec3(1.0,0.0,1.0),vec3(0.6,0.3333,0.7882),vec3(1.0),vec3(1.0));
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
int _37;
uint _38;
bool _39;
float _40;
vec3 _41;
vec4 _42;
float _43;
uvec3 _44;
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
float e;
float f;
float g;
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
vec3 r;
vec3 s;
vec3 t;
highp float u;
highp float v;
highp float w;
highp float x;
highp float y;
highp float z;
highp float az;
highp float bz;
highp float cz;
highp float dz;
vec3 ez;
vec3 fz;
vec3 gz;
highp float hz;
highp float iz;
highp float jz;
highp float kz;
highp float lz;
highp float mz;
highp float nz;
highp float oz;
highp float pz;
highp float qz;
float rz;
vec3 sz;
vec3 tz;
vec3 uz;
highp float vz;
highp float wz;
highp float xz;
highp float yz;
highp float zz;
highp float azz;
highp float bzz;
highp float czz;
highp float dzz;
highp float ezz;
float fzz;
float gzz;
float hzz;
float izz;
float jzz;
float kzz;
float lzz;
float mzz;
float nzz;
vec3 ozz;
float pzz;
vec3 qzz;
float rzz;
vec3 szz;
float tzz;
vec3 uzz;
float vzz;
vec3 wzz;
float xzz;
float yzz;
float zzz;
vec3 azzz;
vec3 bzzz;
vec3 czzz;
vec3 dzzz;
float ezzz;
float fzzz;
float gzzz;
float hzzz;
float izzz;
vec3 jzzz;
float kzzz;
vec3 lzzz;
vec3 mzzz;
float nzzz;
float ozzz;
float pzzz;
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
uniform mediump sampler2DArray materialParams_tride_images_1;
uniform mediump sampler2DArray sampler0_ssao;
uniform mediump sampler2D sampler0_iblDFG;
uniform mediump samplerCube sampler0_iblSpecular;
uniform mediump samplerCube sampler0_fog;
in highp vec2 vertex_uv01;
in vec3 vertex_worldNormal;
in vec4 vertex_worldTangent;
in highp vec4 vertex_worldPosition;
in highp vec4 vertex_position;
in highp vec4 variable_trideObject;
in highp vec4 variable_trideNormal;
flat in highp int instance_index;
layout(location=0) out vec4 fragColor;
highp int object_uniforms_flagsChannels;
highp vec3 shading_position;
vec3 shading_normal;
vec3 shading_view;
float shading_NoV;
float evaluateSSAO(inout SSAOInterpolationCache cache)
{
if (frameUniforms.az<0.0)
{
return 1.0;
}
if (frameUniforms.az>0.0)
{
highp vec2 _25132=cache.uv;
highp vec3 _15293=vec3(_25132,0.0);
highp ivec2 _18882=textureSize(sampler0_ssao,0).xy;
highp ivec2 _14331=ivec2(floor((_15293.xy*vec2(_18882))-vec2(0.5)));
highp ivec2 _16346=_18882-ivec2(1);
highp int _14649=int(_15293.z);
vec3 _22376=texelFetch(sampler0_ssao,ivec3(clamp(_14331+ivec2(0,1),ivec2(0),_16346),_14649),0).xyz;
vec3 _22377=texelFetch(sampler0_ssao,ivec3(clamp(_14331+ivec2(1),ivec2(0),_16346),_14649),0).xyz;
vec3 _22378=texelFetch(sampler0_ssao,ivec3(clamp(_14331+ivec2(1,0),ivec2(0),_16346),_14649),0).xyz;
vec3 _18915=texelFetch(sampler0_ssao,ivec3(clamp(_14331,ivec2(0),_16346),_14649),0).xyz;
vec4 _15328=vec4(_22376.y,_22377.y,_22378.y,_18915.y);
vec4 _15329=vec4(_22376.z,_22377.z,_22378.z,_18915.z);
vec2 _16315=vec2(_15328.x,_15329.x);
vec4 _20970;
_20970.x=(_16315.x*0.99610895)+(_16315.y*0.0038910506);
vec2 _16317=vec2(_15328.y,_15329.y);
_20970.y=(_16317.x*0.99610895)+(_16317.y*0.0038910506);
vec2 _16318=vec2(_15328.z,_15329.z);
_20970.z=(_16318.x*0.99610895)+(_16318.y*0.0038910506);
vec2 _16319=vec2(_15328.w,_15329.w);
_20970.w=(_16319.x*0.99610895)+(_16319.y*0.0038910506);
highp vec4 _17313=_20970*(-frameUniforms.w);
vec4 mp_copy_17313=_17313;
highp vec2 _25192=fract((cache.uv*vec2(vec3(textureSize(sampler0_ssao,0)).xy))-vec2(0.5));
float _13313=_25192.x;
float _14478=1.0-_13313;
float _10035=_25192.y;
vec4 _14057;
_14057.x=_14478*_10035;
_14057.y=_13313*_10035;
float _11016=1.0-_10035;
_14057.z=_13313*_11016;
_14057.w=_14478*_11016;
vec4 _22192=(vec4(dot(vec3(frameUniforms.a[0].z,frameUniforms.a[1].z,frameUniforms.a[2].z),shading_position)+frameUniforms.a[3].z)-mp_copy_17313)*frameUniforms.az;
highp vec4 hp_copy_22192=_22192;
highp vec4 _11706=max(vec4(6.1035156e-05),vec4(1.0)-(hp_copy_22192*hp_copy_22192))*_14057;
cache.weights=_11706/vec4(((_11706.x+_11706.y)+_11706.z)+_11706.w);
return dot(vec4(_22376.x,_22377.x,_22378.x,_18915.x),cache.weights);
}
else
{
return textureLod(sampler0_ssao,vec3(cache.uv,0.0),0.0).x;
}
}
float sphericalCapsIntersection(float cosCap1,float cosCap2,float cosDistance)
{
float _8985=(((-0.1565827)*cosCap1)+1.570796)*sqrt(1.0-cosCap1);
float _6689=(((-0.1565827)*cosCap2)+1.570796)*sqrt(1.0-cosCap2);
float _6345=abs(cosDistance);
float _7904=(((-0.1565827)*_6345)+1.570796)*sqrt(1.0-_6345);
float _14173;
if (cosDistance>=0.0)
{
_14173=_7904;
}
else
{
_14173=3.1415927-_7904;
}
float _6846;
if (min(_8985,_6689)<=(max(_8985,_6689)-_14173))
{
return 1.0-max(cosCap1,cosCap2);
}
else
{
_6846=_8985+_6689;
if (_6846<=_14173)
{
return 0.0;
}
}
float _18906=abs(_8985-_6689);
float _12155=1.0-clamp((_14173-_18906)/max(_6846-_18906,0.0001),0.0,1.0);
return ((_12155*_12155)*(((-2.0)*_12155)+3.0))*(1.0-max(cosCap1,cosCap2));
}
vec3 diffuseIrradiance(vec3 n)
{
vec3 _19796;
if (CONFIG_STATIC_TEXTURE_TARGET_WORKAROUND)
{
_19796=textureLod(sampler0_iblSpecular,n,frameUniforms.lz).xyz;
}
else
{
_19796=_32;
}
if (frameUniforms.mz[0].x==65504.0)
{
if (CONFIG_STATIC_TEXTURE_TARGET_WORKAROUND)
{
return _19796;
}
else
{
return textureLod(sampler0_iblSpecular,n,frameUniforms.lz).xyz;
}
}
else
{
vec3 _10972;
if (_2)
{
_10972=frameUniforms.mz[0]+(((frameUniforms.mz[1]*n.y)+(frameUniforms.mz[2]*n.z))+(frameUniforms.mz[3]*n.x));
}
else
{
_10972=frameUniforms.mz[0];
}
vec3 _16208;
if (_3)
{
_16208=_10972+(((((frameUniforms.mz[4]*(n.y*n.x))+(frameUniforms.mz[5]*(n.y*n.z)))+(frameUniforms.mz[6]*(((3.0*n.z)*n.z)-1.0)))+(frameUniforms.mz[7]*(n.z*n.x)))+(frameUniforms.mz[8]*((n.x*n.x)-(n.y*n.y))));
}
else
{
_16208=_10972;
}
return max(_16208,vec3(0.0));
}
}
void evaluateDirectionalLight(MaterialInputs material,PixelParams pixel,inout vec3 color)
{
Light _23241=Light(frameUniforms.pz,frameUniforms.nz,1.0,_41,clamp(dot(shading_normal,frameUniforms.nz),0.0,1.0),_41,_40,_39,_39,_38,_37,frameUniforms.ez & 255);
highp int _7414=_23241.channels;
int mp_copy_7414=_7414;
highp int _17311=object_uniforms_flagsChannels & 255;
int mp_copy_17311=_17311;
if ((mp_copy_7414 & mp_copy_17311)==0)
{
return;
}
if (_23241.NoL<=0.0)
{
return;
}
vec3 _17012=_23241.l;
vec3 _18527=normalize(shading_view+_17012);
float _25042=_23241.NoL;
vec3 _9923=cross(shading_normal,_18527);
float _10378=clamp(dot(shading_normal,_18527),0.0,1.0)*pixel.roughness;
float _16769=min(pixel.roughness/(dot(_9923,_9923)+(_10378*_10378)),453.5);
float _12043=pow(1.0-clamp(dot(_17012,_18527),0.0,1.0),5.0);
color += ((((pixel.diffuseColor*0.31830987)+(((vec3(_12043)+(pixel.f0*(1.0-_12043)))*((_16769*(_16769*0.31830987))*(0.5/max(mix((2.0*_25042)*shading_NoV,_25042+shading_NoV,pixel.roughness),7.7e-06))))*pixel.energyCompensation))*_23241.colorIntensity.xyz)*(((_23241.colorIntensity.w*_23241.attenuation)*_25042)*1.0));
}
void evaluateExtraDirectionalLights(MaterialInputs material,PixelParams pixel,inout vec3 color)
{
highp int _15590=object_uniforms_flagsChannels & 255;
int mp_copy_15590=_15590;
if (_4)
{
return;
}
for (int _20370=0; _20370<frameUniforms.hzzz; _20370++)
{
float _24480=clamp(dot(shading_normal,frameUniforms.fzzz[_20370].xyz),0.0,1.0);
highp int _24269=int(frameUniforms.fzzz[_20370].w);
int mp_copy_24269=_24269;
if ((mp_copy_24269 & mp_copy_15590)!=0)
{
if (_24480>0.0)
{
Light _10669=Light(frameUniforms.gzzz[_20370],frameUniforms.fzzz[_20370].xyz,1.0,_5,_24480,_5,_6,_7,_7,_14,_15,_24269);
vec3 _6438=_10669.l;
vec3 _21063=normalize(shading_view+_6438);
float _8506=_10669.NoL;
vec3 _12458=cross(shading_normal,_21063);
float _12913=clamp(dot(shading_normal,_21063),0.0,1.0)*pixel.roughness;
float _12847=min(pixel.roughness/(dot(_12458,_12458)+(_12913*_12913)),453.5);
float _8166=pow(1.0-clamp(dot(_6438,_21063),0.0,1.0),5.0);
color += ((((pixel.diffuseColor*0.31830987)+(((vec3(_8166)+(pixel.f0*(1.0-_8166)))*((_12847*(_12847*0.31830987))*(0.5/max(mix((2.0*_8506)*shading_NoV,_8506+shading_NoV,pixel.roughness),7.7e-06))))*pixel.energyCompensation))*_10669.colorIntensity.xyz)*(((_10669.colorIntensity.w*_10669.attenuation)*_8506)*1.0));
}
}
}
}
vec4 fog(highp vec3 view,mediump samplerCube fogColorTexture)
{
highp float _11064=length(view);
if (_11064<frameUniforms.gzz)
{
return vec4(0.0);
}
if (_11064>frameUniforms.kzz)
{
return vec4(0.0);
}
highp float _10432=frameUniforms.jzz*view.y;
highp float _10548;
if (abs(_10432)>0.00125)
{
_10548=(frameUniforms.fzz.z-(frameUniforms.fzz.x*exp(frameUniforms.fzz.y-_10432)))/_10432;
}
else
{
_10548=frameUniforms.fzz.z;
}
highp float _11360=exp(-(_10548*max(_11064-frameUniforms.gzz,0.0)));
float mp_copy_11360=_11360;
float _7803=min(1.0-mp_copy_11360,frameUniforms.hzz);
vec3 _22857;
if (frameUniforms.mzz>0.0)
{
highp float _9288=(_11064*frameUniforms.pzz)-frameUniforms.qzz;
float mp_copy_9288=_9288;
highp vec2 _11390=unpackHalf2x16(frameUniforms.izz);
_22857=frameUniforms.lzz*textureLod(fogColorTexture,transpose(mat3(frameUniforms.i[0].xyz,frameUniforms.i[1].xyz,frameUniforms.i[2].xyz))*view,mix(_11390.y,_11390.x,clamp(mp_copy_9288,0.0,1.0))).xyz;
}
else
{
_22857=frameUniforms.lzz;
}
vec3 _23551=_22857*(frameUniforms.kz*_7803);
vec3 _20469;
if (frameUniforms.ozz>0.0)
{
highp float _22650=exp(-(_10548*max(_11064-frameUniforms.nzz,0.0)));
float mp_copy_22650=_22650;
highp float _24843=max(dot(normalize(view),frameUniforms.nz),0.0);
float mp_copy_24843=_24843;
_20469=_23551+((frameUniforms.pz.xyz*frameUniforms.pz.w)*(pow(mp_copy_24843,frameUniforms.ozz)*(1.0-mp_copy_22650)));
}
else
{
_20469=_23551;
}
return vec4(_20469,_7803);
}
void main()
{
object_uniforms_flagsChannels=objectUniforms.a[instance_index].flagsChannels;
vec3 _13536=vertex_worldNormal;
highp vec3 hp_copy_13536=_13536;
vec3 _14426=vertex_worldTangent.xyz;
highp vec3 hp_copy_14426=_14426;
highp vec3 _10382=normalize(hp_copy_13536);
highp mat3 _17450=mat3(vec3(_14426),vec3(cross(hp_copy_13536,hp_copy_14426)*sign(vertex_worldTangent.w)),vec3(_13536));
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
MaterialInputs _18345=MaterialInputs(vec4(1.0),1.0,0.0,0.5,1.0,vec4(0.0,0.0,0.0,1.0),_16,_21,_21,_21,_21,_21,_21,_21,_16,vec3(0.0,0.0,1.0));
highp float _22241=_18345.reflectance;
highp float _22242=_18345.ambientOcclusion;
highp vec3 _22244=_18345.sheenColor;
highp float _22245=_18345.sheenRoughness;
highp float _22246=_18345.iridescence;
highp float _22247=_18345.iridescenceIor;
highp float _22248=_18345.iridescenceThickness;
highp float _22249=_18345.clearCoat;
highp float _22250=_18345.clearCoatRoughness;
highp float _21855=_18345.anisotropy;
highp vec3 _6244=_18345.anisotropyDirection;
NodeCtx _13120=NodeCtx(vertex_uv01,vec2(0.0),variable_trideObject.xyz,normalize(variable_trideNormal.xyz),vec3(0.0),vec3(0.0,1.0,0.0),0.0);
highp vec2 _15851=_13120.uv0;
highp float _14892=_15851.x;
vec3 _24138=texture(materialParams_tride_images_1,vec3(_14892,_15851.y,P.n19_layer)).xyz;
vec3 _11003=mix(_24138,vec3(1.0)-_24138,vec3(clamp(P.n19_invert,0.0,1.0)))*P.n19_power;
vec4 _8673;
_8673.x=_11003.x;
_8673.y=_11003.y;
_8673.z=_11003.z;
float _14291=dot(_8673.xyz,vec3(0.2126,0.7152,0.0722))*P.bumpHeight;
highp float hp_copy_14291=_14291;
highp vec3 _11470=dFdx(shading_position);
highp vec3 _23054=dFdy(shading_position);
highp vec3 _9178=cross(_23054,_10382);
highp float _25184=dot(_11470,_9178);
highp float _9740=dFdx(hp_copy_14291);
highp float _9363=dFdy(hp_copy_14291);
highp vec3 _7071;
if (_25184!=0.0)
{
_7071=normalize((_10382*abs(_25184))-(((_9178*_9740)+(cross(_10382,_11470)*_9363))*sign(_25184)));
}
else
{
_7071=_10382;
}
highp vec3 _13913=normalize(inverse(_17450)*_7071);
shading_normal=normalize(_17450*MaterialInputs(_18345.baseColor,_18345.roughness,_18345.metallic,_22241,_22242,_18345.emissive,_22244,_22245,_22246,_22247,_22248,_22249,_22250,_21855,_6244,_13913).normal);
float _6437=dot(shading_normal,shading_view);
vec3 _14577=(shading_normal*(2.0*_6437))-shading_view;
shading_NoV=max(_6437,0.0001);
highp vec3 _23055=_13120.pos;
vec4 _16005=texture(materialParams_tride_images_0,vec3(_14892,_15851.y,P.n0_layer));
vec3 _24139=_16005.xyz;
vec3 _11004=mix(_24139,vec3(1.0)-_24139,vec3(clamp(P.n0_invert,0.0,1.0)))*P.n0_power;
vec4 _8674=_16005;
_8674.x=_11004.x;
_8674.y=_11004.y;
_8674.z=_11004.z;
vec3 _21101=_8674.xyz*P.n1_brightness;
vec3 _22171=mix(_21101,vec3(1.0)-_21101,vec3(clamp(P.n1_invert,0.0,1.0)));
float _24909=P.n1_hue;
highp float hp_copy_24909=_24909;
float _22327=P.n1_saturation;
highp float hp_copy_22327=_22327;
float _8607=_22171.z;
highp float hp_copy_8607=_8607;
float _13052=_22171.y;
highp float hp_copy_13052=_13052;
highp vec4 _25188=mix(vec4(_22171.zy,-1.0,0.6666667),vec4(_22171.yz,0.0,-0.33333334),vec4(step(hp_copy_8607,hp_copy_13052)));
float _7443=_22171.x;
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
vec4 _13745=vec4(mix(_8674.xyz,(((pow(max(mp_copy_11856,vec3(0.0)),vec3(1.0/max(P.n1_gamma,0.01)))-vec3(0.5))*(1.0+P.n1_contrast))+vec3(0.5))*(P.n1_gain*exp2(P.n1_exposure)),vec3(clamp(P.n1_mask,0.0,1.0))),_8674.w);
vec3 _10936=P.n2_scale;
highp vec3 hp_copy_10936=_10936;
vec3 _24369=P.n2_rotation;
highp vec3 hp_copy_24369=_24369;
highp vec3 _9550=radians(hp_copy_24369);
highp float _15023=_9550.x;
highp float _16189=cos(_15023);
highp float _6395=sin(_15023);
highp float _18354=_9550.y;
highp float _18572=cos(_18354);
highp float _6396=sin(_18354);
highp float _18355=_9550.z;
highp float _18573=cos(_18355);
highp float _6397=sin(_18355);
highp vec3 _6533=(((mat3(vec3(1.0,0.0,0.0),vec3(0.0,_16189,-_6395),vec3(0.0,_6395,_16189))*mat3(vec3(_18572,0.0,_6396),vec3(0.0,1.0,0.0),vec3(-_6396,0.0,_18572)))*mat3(vec3(_18573,-_6397,0.0),vec3(_6397,_18573,0.0),vec3(0.0,0.0,1.0)))*(_23055-P.n2_translation))/(max(abs(hp_copy_10936),vec3(1e-06))*((step(vec3(0.0),hp_copy_10936)*2.0)-vec3(1.0)));
highp float _19333=fract(P.n3_phase);
highp uint _22563=uint(int(floor(P.n3_seed)));
highp uint _9858=uint(clamp(floor(P.n3_loopCells+0.5),1.0,65536.0));
highp int _20736=int(clamp(floor(P.n3_octaves+0.5),1.0,16.0));
highp float _20823=clamp(P.n3_omega,0.0,1.0);
highp float _11615=clamp(P.n3_lacunarity,1.0,8.0);
int _9826;
highp float _13136;
highp float _15822;
highp float _16305;
highp float _17114;
_13136=0.0;
_16305=0.0;
_17114=1.0;
_15822=1.0;
_9826=0;
highp float _7677;
highp float _12915;
highp float _20114;
highp float _20190;
for (; _9826<16; _13136=_20190,_16305=_20114,_17114=_12915,_15822=_7677,_9826++)
{
if (_9826>=_20736)
{
break;
}
uint _7748=uint(_9826);
highp uint hp_copy_7748=_7748;
highp uint _18115=_9858 << _7748;
highp uint _8556=(_22563*747796405u)+2891336453u;
highp uint _17202=((_8556 >> ((_8556 >> 28u)+4u)) ^ _8556)*277803737u;
highp uint _13949=((((_17202 >> 22u) ^ _17202)+(0u | hp_copy_7748))*747796405u)+2891336453u;
highp uint _17203=((_13949 >> ((_13949 >> 28u)+4u)) ^ _13949)*277803737u;
highp vec3 _24507=_6533*_15822;
highp float _13999=_19333*float(_18115);
highp vec3 _23077=floor(_24507);
highp vec3 _21401=_24507-_23077;
highp uvec3 _19222=uvec3(ivec3(_23077));
highp float _17529=floor(_13999);
highp float _17791=_13999-_17529;
highp uint _14532=uint(_17529) % _18115;
highp uint _9386=(_14532+1u) % _18115;
highp uint _17076=((_17203 >> 22u) ^ _17203)+_19222.x;
highp uint _13950=(_17076*747796405u)+2891336453u;
highp uint _17204=((_13950 >> ((_13950 >> 28u)+4u)) ^ _13950)*277803737u;
highp uint _13951=((_17076+1u)*747796405u)+2891336453u;
highp uint _17205=((_13951 >> ((_13951 >> 28u)+4u)) ^ _13951)*277803737u;
highp uint _13033=_19222.y;
highp uint _24302=((_17204 >> 22u) ^ _17204)+_13033;
highp uint _13952=(_24302*747796405u)+2891336453u;
highp uint _17206=((_13952 >> ((_13952 >> 28u)+4u)) ^ _13952)*277803737u;
highp uint _21230=((_17205 >> 22u) ^ _17205)+_13033;
highp uint _13953=(_21230*747796405u)+2891336453u;
highp uint _17207=((_13953 >> ((_13953 >> 28u)+4u)) ^ _13953)*277803737u;
highp uint _13954=((_24302+1u)*747796405u)+2891336453u;
highp uint _17208=((_13954 >> ((_13954 >> 28u)+4u)) ^ _13954)*277803737u;
highp uint _13955=((_21230+1u)*747796405u)+2891336453u;
highp uint _17209=((_13955 >> ((_13955 >> 28u)+4u)) ^ _13955)*277803737u;
highp uvec4 _9317=uvec4((_17206 >> 22u) ^ _17206,(_17207 >> 22u) ^ _17207,(_17208 >> 22u) ^ _17208,(_17209 >> 22u) ^ _17209);
highp uint _17495=_19222.z;
highp uint _10654=_9317.x+_17495;
highp uint _13956=(_10654*747796405u)+2891336453u;
highp uint _17210=((_13956 >> ((_13956 >> 28u)+4u)) ^ _13956)*277803737u;
highp uint _24303=_9317.y+_17495;
highp uint _13957=(_24303*747796405u)+2891336453u;
highp uint _17211=((_13957 >> ((_13957 >> 28u)+4u)) ^ _13957)*277803737u;
highp uint _24304=_9317.z+_17495;
highp uint _13958=(_24304*747796405u)+2891336453u;
highp uint _17212=((_13958 >> ((_13958 >> 28u)+4u)) ^ _13958)*277803737u;
highp uint _24305=_9317.w+_17495;
highp uint _13959=(_24305*747796405u)+2891336453u;
highp uint _17213=((_13959 >> ((_13959 >> 28u)+4u)) ^ _13959)*277803737u;
highp uvec4 _21226=uvec4((_17210 >> 22u) ^ _17210,(_17211 >> 22u) ^ _17211,(_17212 >> 22u) ^ _17212,(_17213 >> 22u) ^ _17213);
highp uint _13960=((_10654+1u)*747796405u)+2891336453u;
highp uint _17214=((_13960 >> ((_13960 >> 28u)+4u)) ^ _13960)*277803737u;
highp uint _13961=((_24303+1u)*747796405u)+2891336453u;
highp uint _17215=((_13961 >> ((_13961 >> 28u)+4u)) ^ _13961)*277803737u;
highp uint _13962=((_24304+1u)*747796405u)+2891336453u;
highp uint _17216=((_13962 >> ((_13962 >> 28u)+4u)) ^ _13962)*277803737u;
highp uint _13963=((_24305+1u)*747796405u)+2891336453u;
highp uint _17217=((_13963 >> ((_13963 >> 28u)+4u)) ^ _13963)*277803737u;
highp uvec4 _10305=uvec4((_17214 >> 22u) ^ _17214,(_17215 >> 22u) ^ _17215,(_17216 >> 22u) ^ _17216,(_17217 >> 22u) ^ _17217);
highp float _15510=_21401.x;
highp float _12963=_21401.y;
highp float _12964=_21401.z;
highp vec3 _10986=vec3(((_15510*_15510)*_15510)*((_15510*((_15510*6.0)-15.0))+1e+01),((_12963*_12963)*_12963)*((_12963*((_12963*6.0)-15.0))+1e+01),((_12964*_12964)*_12964)*((_12964*((_12964*6.0)-15.0))+1e+01));
highp uint _24975=_21226.x;
highp uint _13964=((_24975+_14532)*747796405u)+2891336453u;
highp uint _17218=((_13964 >> ((_13964 >> 28u)+4u)) ^ _13964)*277803737u;
highp uint _7645=((_17218 >> 22u) ^ _17218) >> 27u;
highp float _21381=(_7645<24u) ? _15510 : _12963;
highp float _17361=(_7645<16u) ? _12963 : _12964;
highp float _13401=(_7645<8u) ? _12964 : _17791;
highp float _19671;
if ((_7645 & 1u)==0u)
{
_19671=_21381;
}
else
{
_19671=-_21381;
}
highp float _13259;
if ((_7645 & 2u)==0u)
{
_13259=_17361;
}
else
{
_13259=-_17361;
}
highp float _11017;
if ((_7645 & 4u)==0u)
{
_11017=_13401;
}
else
{
_11017=-_13401;
}
highp float _7607=(_19671+_13259)+_11017;
highp uint _18261=_21226.y;
highp uint _13965=((_18261+_14532)*747796405u)+2891336453u;
highp uint _17220=((_13965 >> ((_13965 >> 28u)+4u)) ^ _13965)*277803737u;
highp float _24977=_15510-1.0;
highp uint _22597=((_17220 >> 22u) ^ _17220) >> 27u;
highp float _21382=(_22597<24u) ? _24977 : _12963;
highp float _17362=(_22597<16u) ? _12963 : _12964;
highp float _13402=(_22597<8u) ? _12964 : _17791;
highp float _19672;
if ((_22597 & 1u)==0u)
{
_19672=_21382;
}
else
{
_19672=-_21382;
}
highp float _13260;
if ((_22597 & 2u)==0u)
{
_13260=_17362;
}
else
{
_13260=-_17362;
}
highp float _11018;
if ((_22597 & 4u)==0u)
{
_11018=_13402;
}
else
{
_11018=-_13402;
}
highp float _24247=_7607+(_10986.x*(((_19672+_13260)+_11018)-_7607));
highp uint _24488=_21226.z;
highp uint _13966=((_24488+_14532)*747796405u)+2891336453u;
highp uint _17221=((_13966 >> ((_13966 >> 28u)+4u)) ^ _13966)*277803737u;
highp float _24978=_12963-1.0;
highp uint _22598=((_17221 >> 22u) ^ _17221) >> 27u;
highp float _21383=(_22598<24u) ? _15510 : _24978;
highp float _17363=(_22598<16u) ? _24978 : _12964;
highp float _13403=(_22598<8u) ? _12964 : _17791;
highp float _19673;
if ((_22598 & 1u)==0u)
{
_19673=_21383;
}
else
{
_19673=-_21383;
}
highp float _13261;
if ((_22598 & 2u)==0u)
{
_13261=_17363;
}
else
{
_13261=-_17363;
}
highp float _11019;
if ((_22598 & 4u)==0u)
{
_11019=_13403;
}
else
{
_11019=-_13403;
}
highp float _7608=(_19673+_13261)+_11019;
highp uint _18262=_21226.w;
highp uint _13967=((_18262+_14532)*747796405u)+2891336453u;
highp uint _17222=((_13967 >> ((_13967 >> 28u)+4u)) ^ _13967)*277803737u;
highp uint _7646=((_17222 >> 22u) ^ _17222) >> 27u;
highp float _21384=(_7646<24u) ? _24977 : _24978;
highp float _17364=(_7646<16u) ? _24978 : _12964;
highp float _13404=(_7646<8u) ? _12964 : _17791;
highp float _19674;
if ((_7646 & 1u)==0u)
{
_19674=_21384;
}
else
{
_19674=-_21384;
}
highp float _13262;
if ((_7646 & 2u)==0u)
{
_13262=_17364;
}
else
{
_13262=-_17364;
}
highp float _11967;
if ((_7646 & 4u)==0u)
{
_11967=_13404;
}
else
{
_11967=-_13404;
}
highp uint _24489=_10305.x;
highp uint _13968=((_24489+_14532)*747796405u)+2891336453u;
highp uint _17223=((_13968 >> ((_13968 >> 28u)+4u)) ^ _13968)*277803737u;
highp float _24979=_12964-1.0;
highp uint _22599=((_17223 >> 22u) ^ _17223) >> 27u;
highp float _21385=(_22599<24u) ? _15510 : _12963;
highp float _17365=(_22599<16u) ? _12963 : _24979;
highp float _13405=(_22599<8u) ? _24979 : _17791;
highp float _19675;
if ((_22599 & 1u)==0u)
{
_19675=_21385;
}
else
{
_19675=-_21385;
}
highp float _13263;
if ((_22599 & 2u)==0u)
{
_13263=_17365;
}
else
{
_13263=-_17365;
}
highp float _11020;
if ((_22599 & 4u)==0u)
{
_11020=_13405;
}
else
{
_11020=-_13405;
}
highp float _7609=(_19675+_13263)+_11020;
highp uint _18263=_10305.y;
highp uint _13969=((_18263+_14532)*747796405u)+2891336453u;
highp uint _17224=((_13969 >> ((_13969 >> 28u)+4u)) ^ _13969)*277803737u;
highp uint _7647=((_17224 >> 22u) ^ _17224) >> 27u;
highp float _21386=(_7647<24u) ? _24977 : _12963;
highp float _17366=(_7647<16u) ? _12963 : _24979;
highp float _13406=(_7647<8u) ? _24979 : _17791;
highp float _19676;
if ((_7647 & 1u)==0u)
{
_19676=_21386;
}
else
{
_19676=-_21386;
}
highp float _13264;
if ((_7647 & 2u)==0u)
{
_13264=_17366;
}
else
{
_13264=-_17366;
}
highp float _11970;
if ((_7647 & 4u)==0u)
{
_11970=_13406;
}
else
{
_11970=-_13406;
}
highp float _24249=_7609+(_10986.x*(((_19676+_13264)+_11970)-_7609));
highp uint _24490=_10305.z;
highp uint _13970=((_24490+_14532)*747796405u)+2891336453u;
highp uint _17225=((_13970 >> ((_13970 >> 28u)+4u)) ^ _13970)*277803737u;
highp uint _7648=((_17225 >> 22u) ^ _17225) >> 27u;
highp float _21387=(_7648<24u) ? _15510 : _24978;
highp float _17367=(_7648<16u) ? _24978 : _24979;
highp float _13407=(_7648<8u) ? _24979 : _17791;
highp float _19677;
if ((_7648 & 1u)==0u)
{
_19677=_21387;
}
else
{
_19677=-_21387;
}
highp float _13265;
if ((_7648 & 2u)==0u)
{
_13265=_17367;
}
else
{
_13265=-_17367;
}
highp float _11021;
if ((_7648 & 4u)==0u)
{
_11021=_13407;
}
else
{
_11021=-_13407;
}
highp float _7610=(_19677+_13265)+_11021;
highp uint _18264=_10305.w;
highp uint _13971=((_18264+_14532)*747796405u)+2891336453u;
highp uint _17226=((_13971 >> ((_13971 >> 28u)+4u)) ^ _13971)*277803737u;
highp uint _7649=((_17226 >> 22u) ^ _17226) >> 27u;
highp float _21388=(_7649<24u) ? _24977 : _24978;
highp float _17368=(_7649<16u) ? _24978 : _24979;
highp float _13408=(_7649<8u) ? _24979 : _17791;
highp float _19678;
if ((_7649 & 1u)==0u)
{
_19678=_21388;
}
else
{
_19678=-_21388;
}
highp float _13266;
if ((_7649 & 2u)==0u)
{
_13266=_17368;
}
else
{
_13266=-_17368;
}
highp float _11971;
if ((_7649 & 4u)==0u)
{
_11971=_13408;
}
else
{
_11971=-_13408;
}
highp float _15692=_24247+(_10986.y*((_7608+(_10986.x*(((_19674+_13262)+_11967)-_7608)))-_24247));
highp float _15597=_15692+(_10986.z*((_24249+(_10986.y*((_7610+(_10986.x*(((_19678+_13266)+_11971)-_7610)))-_24249)))-_15692));
highp float _8872=_17791-1.0;
highp uint _13972=((_24975+_9386)*747796405u)+2891336453u;
highp uint _17227=((_13972 >> ((_13972 >> 28u)+4u)) ^ _13972)*277803737u;
highp uint _7650=((_17227 >> 22u) ^ _17227) >> 27u;
highp float _21389=(_7650<24u) ? _15510 : _12963;
highp float _17369=(_7650<16u) ? _12963 : _12964;
highp float _13409=(_7650<8u) ? _12964 : _8872;
highp float _19679;
if ((_7650 & 1u)==0u)
{
_19679=_21389;
}
else
{
_19679=-_21389;
}
highp float _13267;
if ((_7650 & 2u)==0u)
{
_13267=_17369;
}
else
{
_13267=-_17369;
}
highp float _11910;
if ((_7650 & 4u)==0u)
{
_11910=_13409;
}
else
{
_11910=-_13409;
}
highp float _18623=(_19679+_13267)+_11910;
highp uint _13973=((_18261+_9386)*747796405u)+2891336453u;
highp uint _17228=((_13973 >> ((_13973 >> 28u)+4u)) ^ _13973)*277803737u;
highp uint _7651=((_17228 >> 22u) ^ _17228) >> 27u;
highp float _21390=(_7651<24u) ? _24977 : _12963;
highp float _17370=(_7651<16u) ? _12963 : _12964;
highp float _13410=(_7651<8u) ? _12964 : _8872;
highp float _19680;
if ((_7651 & 1u)==0u)
{
_19680=_21390;
}
else
{
_19680=-_21390;
}
highp float _13268;
if ((_7651 & 2u)==0u)
{
_13268=_17370;
}
else
{
_13268=-_17370;
}
highp float _11972;
if ((_7651 & 4u)==0u)
{
_11972=_13410;
}
else
{
_11972=-_13410;
}
highp float _16192=_18623+(_10986.x*(((_19680+_13268)+_11972)-_18623));
highp uint _13974=((_24488+_9386)*747796405u)+2891336453u;
highp uint _17229=((_13974 >> ((_13974 >> 28u)+4u)) ^ _13974)*277803737u;
highp uint _7652=((_17229 >> 22u) ^ _17229) >> 27u;
highp float _21391=(_7652<24u) ? _15510 : _24978;
highp float _17371=(_7652<16u) ? _24978 : _12964;
highp float _13411=(_7652<8u) ? _12964 : _8872;
highp float _19681;
if ((_7652 & 1u)==0u)
{
_19681=_21391;
}
else
{
_19681=-_21391;
}
highp float _13269;
if ((_7652 & 2u)==0u)
{
_13269=_17371;
}
else
{
_13269=-_17371;
}
highp float _11911;
if ((_7652 & 4u)==0u)
{
_11911=_13411;
}
else
{
_11911=-_13411;
}
highp float _18624=(_19681+_13269)+_11911;
highp uint _13975=((_18262+_9386)*747796405u)+2891336453u;
highp uint _17230=((_13975 >> ((_13975 >> 28u)+4u)) ^ _13975)*277803737u;
highp uint _7653=((_17230 >> 22u) ^ _17230) >> 27u;
highp float _21392=(_7653<24u) ? _24977 : _24978;
highp float _17372=(_7653<16u) ? _24978 : _12964;
highp float _13412=(_7653<8u) ? _12964 : _8872;
highp float _19682;
if ((_7653 & 1u)==0u)
{
_19682=_21392;
}
else
{
_19682=-_21392;
}
highp float _13270;
if ((_7653 & 2u)==0u)
{
_13270=_17372;
}
else
{
_13270=-_17372;
}
highp float _11973;
if ((_7653 & 4u)==0u)
{
_11973=_13412;
}
else
{
_11973=-_13412;
}
highp uint _13976=((_24489+_9386)*747796405u)+2891336453u;
highp uint _17231=((_13976 >> ((_13976 >> 28u)+4u)) ^ _13976)*277803737u;
highp uint _7654=((_17231 >> 22u) ^ _17231) >> 27u;
highp float _21393=(_7654<24u) ? _15510 : _12963;
highp float _17373=(_7654<16u) ? _12963 : _24979;
highp float _13413=(_7654<8u) ? _24979 : _8872;
highp float _19683;
if ((_7654 & 1u)==0u)
{
_19683=_21393;
}
else
{
_19683=-_21393;
}
highp float _13271;
if ((_7654 & 2u)==0u)
{
_13271=_17373;
}
else
{
_13271=-_17373;
}
highp float _11912;
if ((_7654 & 4u)==0u)
{
_11912=_13413;
}
else
{
_11912=-_13413;
}
highp float _18625=(_19683+_13271)+_11912;
highp uint _13977=((_18263+_9386)*747796405u)+2891336453u;
highp uint _17232=((_13977 >> ((_13977 >> 28u)+4u)) ^ _13977)*277803737u;
highp uint _7655=((_17232 >> 22u) ^ _17232) >> 27u;
highp float _21394=(_7655<24u) ? _24977 : _12963;
highp float _17374=(_7655<16u) ? _12963 : _24979;
highp float _13414=(_7655<8u) ? _24979 : _8872;
highp float _19684;
if ((_7655 & 1u)==0u)
{
_19684=_21394;
}
else
{
_19684=-_21394;
}
highp float _13272;
if ((_7655 & 2u)==0u)
{
_13272=_17374;
}
else
{
_13272=-_17374;
}
highp float _11974;
if ((_7655 & 4u)==0u)
{
_11974=_13414;
}
else
{
_11974=-_13414;
}
highp float _16194=_18625+(_10986.x*(((_19684+_13272)+_11974)-_18625));
highp uint _13978=((_24490+_9386)*747796405u)+2891336453u;
highp uint _17233=((_13978 >> ((_13978 >> 28u)+4u)) ^ _13978)*277803737u;
highp uint _7656=((_17233 >> 22u) ^ _17233) >> 27u;
highp float _21395=(_7656<24u) ? _15510 : _24978;
highp float _17375=(_7656<16u) ? _24978 : _24979;
highp float _13415=(_7656<8u) ? _24979 : _8872;
highp float _19685;
if ((_7656 & 1u)==0u)
{
_19685=_21395;
}
else
{
_19685=-_21395;
}
highp float _13273;
if ((_7656 & 2u)==0u)
{
_13273=_17375;
}
else
{
_13273=-_17375;
}
highp float _11914;
if ((_7656 & 4u)==0u)
{
_11914=_13415;
}
else
{
_11914=-_13415;
}
highp float _18626=(_19685+_13273)+_11914;
highp uint _13979=((_18264+_9386)*747796405u)+2891336453u;
highp uint _17234=((_13979 >> ((_13979 >> 28u)+4u)) ^ _13979)*277803737u;
highp uint _7657=((_17234 >> 22u) ^ _17234) >> 27u;
highp float _21396=(_7657<24u) ? _24977 : _24978;
highp float _17376=(_7657<16u) ? _24978 : _24979;
highp float _13416=(_7657<8u) ? _24979 : _8872;
highp float _19686;
if ((_7657 & 1u)==0u)
{
_19686=_21396;
}
else
{
_19686=-_21396;
}
highp float _13274;
if ((_7657 & 2u)==0u)
{
_13274=_17376;
}
else
{
_13274=-_17376;
}
highp float _11975;
if ((_7657 & 4u)==0u)
{
_11975=_13416;
}
else
{
_11975=-_13416;
}
highp float _15694=_16192+(_10986.y*((_18624+(_10986.x*(((_19682+_13270)+_11973)-_18624)))-_16192));
_20114=_16305+(_17114*(_15597+((((_17791*_17791)*_17791)*((_17791*((_17791*6.0)-15.0))+1e+01))*((_15694+(_10986.z*((_16194+(_10986.y*((_18626+(_10986.x*(((_19686+_13274)+_11975)-_18626)))-_16194)))-_15694)))-_15597))));
_20190=_13136+(_17114*_17114);
_12915=_17114*_20823;
_7677=_15822*_11615;
}
highp float _19244=((pow(clamp((0.5*(_16305/sqrt(_13136)))+0.5,0.0,1.0),max(P.n3_gamma,0.01))-0.5)*(1.0+P.n3_contrast))+0.5;
vec4 _11530=vec4(vec3(mix(_19244,1.0-_19244,clamp(P.n3_invert,0.0,1.0))*P.n3_power),1.0);
NodeCtx _17759=NodeCtx(_15851,_13120.uv1,_23055,_13120.normal,_13120.wpos,_13120.wnormal,_13120.index);
highp vec3 _8223=_17759.pos;
vec3 _8514=P.n4_scale;
highp vec3 hp_copy_8514=_8514;
vec3 _24370=P.n4_rotation;
highp vec3 hp_copy_24370=_24370;
highp vec3 _9552=radians(hp_copy_24370);
highp float _15024=_9552.x;
highp float _16190=cos(_15024);
highp float _6398=sin(_15024);
highp float _18356=_9552.y;
highp float _18574=cos(_18356);
highp float _6399=sin(_18356);
highp float _18357=_9552.z;
highp float _18575=cos(_18357);
highp float _6400=sin(_18357);
highp vec3 _6534=(((mat3(vec3(1.0,0.0,0.0),vec3(0.0,_16190,-_6398),vec3(0.0,_6398,_16190))*mat3(vec3(_18574,0.0,_6399),vec3(0.0,1.0,0.0),vec3(-_6399,0.0,_18574)))*mat3(vec3(_18575,-_6400,0.0),vec3(_6400,_18575,0.0),vec3(0.0,0.0,1.0)))*(_8223-P.n4_translation))/(max(abs(hp_copy_8514),vec3(1e-06))*((step(vec3(0.0),hp_copy_8514)*2.0)-vec3(1.0)));
highp float _19334=fract(P.n5_phase);
highp uint _22564=uint(int(floor(P.n5_seed)));
highp uint _9859=uint(clamp(floor(P.n5_loopCells+0.5),1.0,65536.0));
highp int _20737=int(clamp(floor(P.n5_octaves+0.5),1.0,16.0));
highp float _20824=clamp(P.n5_omega,0.0,1.0);
highp float _11616=clamp(P.n5_lacunarity,1.0,8.0);
int _9827;
highp float _13137;
highp float _15823;
highp float _16306;
highp float _17115;
_13137=0.0;
_16306=0.0;
_17115=1.0;
_15823=1.0;
_9827=0;
highp float _7678;
highp float _12916;
highp float _20115;
highp float _20191;
for (; _9827<16; _13137=_20191,_16306=_20115,_17115=_12916,_15823=_7678,_9827++)
{
if (_9827>=_20737)
{
break;
}
uint _7749=uint(_9827);
highp uint hp_copy_7749=_7749;
highp uint _18116=_9859 << _7749;
highp uint _8557=(_22564*747796405u)+2891336453u;
highp uint _17235=((_8557 >> ((_8557 >> 28u)+4u)) ^ _8557)*277803737u;
highp uint _13980=((((_17235 >> 22u) ^ _17235)+(0u | hp_copy_7749))*747796405u)+2891336453u;
highp uint _17236=((_13980 >> ((_13980 >> 28u)+4u)) ^ _13980)*277803737u;
highp vec3 _24508=_6534*_15823;
highp float _14000=_19334*float(_18116);
highp vec3 _23078=floor(_24508);
highp vec3 _21402=_24508-_23078;
highp uvec3 _19223=uvec3(ivec3(_23078));
highp float _17530=floor(_14000);
highp float _17792=_14000-_17530;
highp uint _14533=uint(_17530) % _18116;
highp uint _9387=(_14533+1u) % _18116;
highp uint _17077=((_17236 >> 22u) ^ _17236)+_19223.x;
highp uint _13982=(_17077*747796405u)+2891336453u;
highp uint _17237=((_13982 >> ((_13982 >> 28u)+4u)) ^ _13982)*277803737u;
highp uint _13983=((_17077+1u)*747796405u)+2891336453u;
highp uint _17238=((_13983 >> ((_13983 >> 28u)+4u)) ^ _13983)*277803737u;
highp uint _13037=_19223.y;
highp uint _24308=((_17237 >> 22u) ^ _17237)+_13037;
highp uint _13984=(_24308*747796405u)+2891336453u;
highp uint _17239=((_13984 >> ((_13984 >> 28u)+4u)) ^ _13984)*277803737u;
highp uint _21238=((_17238 >> 22u) ^ _17238)+_13037;
highp uint _13985=(_21238*747796405u)+2891336453u;
highp uint _17240=((_13985 >> ((_13985 >> 28u)+4u)) ^ _13985)*277803737u;
highp uint _13986=((_24308+1u)*747796405u)+2891336453u;
highp uint _17241=((_13986 >> ((_13986 >> 28u)+4u)) ^ _13986)*277803737u;
highp uint _13987=((_21238+1u)*747796405u)+2891336453u;
highp uint _17242=((_13987 >> ((_13987 >> 28u)+4u)) ^ _13987)*277803737u;
highp uvec4 _9318=uvec4((_17239 >> 22u) ^ _17239,(_17240 >> 22u) ^ _17240,(_17241 >> 22u) ^ _17241,(_17242 >> 22u) ^ _17242);
highp uint _17496=_19223.z;
highp uint _10655=_9318.x+_17496;
highp uint _13988=(_10655*747796405u)+2891336453u;
highp uint _17243=((_13988 >> ((_13988 >> 28u)+4u)) ^ _13988)*277803737u;
highp uint _24309=_9318.y+_17496;
highp uint _13989=(_24309*747796405u)+2891336453u;
highp uint _17244=((_13989 >> ((_13989 >> 28u)+4u)) ^ _13989)*277803737u;
highp uint _24310=_9318.z+_17496;
highp uint _13990=(_24310*747796405u)+2891336453u;
highp uint _17245=((_13990 >> ((_13990 >> 28u)+4u)) ^ _13990)*277803737u;
highp uint _24311=_9318.w+_17496;
highp uint _13991=(_24311*747796405u)+2891336453u;
highp uint _17246=((_13991 >> ((_13991 >> 28u)+4u)) ^ _13991)*277803737u;
highp uvec4 _21227=uvec4((_17243 >> 22u) ^ _17243,(_17244 >> 22u) ^ _17244,(_17245 >> 22u) ^ _17245,(_17246 >> 22u) ^ _17246);
highp uint _13992=((_10655+1u)*747796405u)+2891336453u;
highp uint _17247=((_13992 >> ((_13992 >> 28u)+4u)) ^ _13992)*277803737u;
highp uint _13993=((_24309+1u)*747796405u)+2891336453u;
highp uint _17249=((_13993 >> ((_13993 >> 28u)+4u)) ^ _13993)*277803737u;
highp uint _13994=((_24310+1u)*747796405u)+2891336453u;
highp uint _17250=((_13994 >> ((_13994 >> 28u)+4u)) ^ _13994)*277803737u;
highp uint _13995=((_24311+1u)*747796405u)+2891336453u;
highp uint _17251=((_13995 >> ((_13995 >> 28u)+4u)) ^ _13995)*277803737u;
highp uvec4 _10306=uvec4((_17247 >> 22u) ^ _17247,(_17249 >> 22u) ^ _17249,(_17250 >> 22u) ^ _17250,(_17251 >> 22u) ^ _17251);
highp float _15511=_21402.x;
highp float _12965=_21402.y;
highp float _12966=_21402.z;
highp vec3 _10987=vec3(((_15511*_15511)*_15511)*((_15511*((_15511*6.0)-15.0))+1e+01),((_12965*_12965)*_12965)*((_12965*((_12965*6.0)-15.0))+1e+01),((_12966*_12966)*_12966)*((_12966*((_12966*6.0)-15.0))+1e+01));
highp uint _24976=_21227.x;
highp uint _13996=((_24976+_14533)*747796405u)+2891336453u;
highp uint _17252=((_13996 >> ((_13996 >> 28u)+4u)) ^ _13996)*277803737u;
highp uint _7658=((_17252 >> 22u) ^ _17252) >> 27u;
highp float _21397=(_7658<24u) ? _15511 : _12965;
highp float _17377=(_7658<16u) ? _12965 : _12966;
highp float _13417=(_7658<8u) ? _12966 : _17792;
highp float _19687;
if ((_7658 & 1u)==0u)
{
_19687=_21397;
}
else
{
_19687=-_21397;
}
highp float _13275;
if ((_7658 & 2u)==0u)
{
_13275=_17377;
}
else
{
_13275=-_17377;
}
highp float _11022;
if ((_7658 & 4u)==0u)
{
_11022=_13417;
}
else
{
_11022=-_13417;
}
highp float _7611=(_19687+_13275)+_11022;
highp uint _18265=_21227.y;
highp uint _13997=((_18265+_14533)*747796405u)+2891336453u;
highp uint _17253=((_13997 >> ((_13997 >> 28u)+4u)) ^ _13997)*277803737u;
highp float _24980=_15511-1.0;
highp uint _22600=((_17253 >> 22u) ^ _17253) >> 27u;
highp float _21398=(_22600<24u) ? _24980 : _12965;
highp float _17378=(_22600<16u) ? _12965 : _12966;
highp float _13418=(_22600<8u) ? _12966 : _17792;
highp float _19688;
if ((_22600 & 1u)==0u)
{
_19688=_21398;
}
else
{
_19688=-_21398;
}
highp float _13276;
if ((_22600 & 2u)==0u)
{
_13276=_17378;
}
else
{
_13276=-_17378;
}
highp float _11023;
if ((_22600 & 4u)==0u)
{
_11023=_13418;
}
else
{
_11023=-_13418;
}
highp float _24250=_7611+(_10987.x*(((_19688+_13276)+_11023)-_7611));
highp uint _24491=_21227.z;
highp uint _13998=((_24491+_14533)*747796405u)+2891336453u;
highp uint _17254=((_13998 >> ((_13998 >> 28u)+4u)) ^ _13998)*277803737u;
highp float _24981=_12965-1.0;
highp uint _22601=((_17254 >> 22u) ^ _17254) >> 27u;
highp float _21399=(_22601<24u) ? _15511 : _24981;
highp float _17379=(_22601<16u) ? _24981 : _12966;
highp float _13419=(_22601<8u) ? _12966 : _17792;
highp float _19689;
if ((_22601 & 1u)==0u)
{
_19689=_21399;
}
else
{
_19689=-_21399;
}
highp float _13277;
if ((_22601 & 2u)==0u)
{
_13277=_17379;
}
else
{
_13277=-_17379;
}
highp float _11024;
if ((_22601 & 4u)==0u)
{
_11024=_13419;
}
else
{
_11024=-_13419;
}
highp float _7612=(_19689+_13277)+_11024;
highp uint _18266=_21227.w;
highp uint _14001=((_18266+_14533)*747796405u)+2891336453u;
highp uint _17255=((_14001 >> ((_14001 >> 28u)+4u)) ^ _14001)*277803737u;
highp uint _7659=((_17255 >> 22u) ^ _17255) >> 27u;
highp float _21400=(_7659<24u) ? _24980 : _24981;
highp float _17380=(_7659<16u) ? _24981 : _12966;
highp float _13420=(_7659<8u) ? _12966 : _17792;
highp float _19690;
if ((_7659 & 1u)==0u)
{
_19690=_21400;
}
else
{
_19690=-_21400;
}
highp float _13278;
if ((_7659 & 2u)==0u)
{
_13278=_17380;
}
else
{
_13278=-_17380;
}
highp float _11976;
if ((_7659 & 4u)==0u)
{
_11976=_13420;
}
else
{
_11976=-_13420;
}
highp uint _24492=_10306.x;
highp uint _14002=((_24492+_14533)*747796405u)+2891336453u;
highp uint _17256=((_14002 >> ((_14002 >> 28u)+4u)) ^ _14002)*277803737u;
highp float _24982=_12966-1.0;
highp uint _22602=((_17256 >> 22u) ^ _17256) >> 27u;
highp float _21403=(_22602<24u) ? _15511 : _12965;
highp float _17381=(_22602<16u) ? _12965 : _24982;
highp float _13421=(_22602<8u) ? _24982 : _17792;
highp float _19691;
if ((_22602 & 1u)==0u)
{
_19691=_21403;
}
else
{
_19691=-_21403;
}
highp float _13279;
if ((_22602 & 2u)==0u)
{
_13279=_17381;
}
else
{
_13279=-_17381;
}
highp float _11025;
if ((_22602 & 4u)==0u)
{
_11025=_13421;
}
else
{
_11025=-_13421;
}
highp float _7613=(_19691+_13279)+_11025;
highp uint _18267=_10306.y;
highp uint _14003=((_18267+_14533)*747796405u)+2891336453u;
highp uint _17257=((_14003 >> ((_14003 >> 28u)+4u)) ^ _14003)*277803737u;
highp uint _7660=((_17257 >> 22u) ^ _17257) >> 27u;
highp float _21404=(_7660<24u) ? _24980 : _12965;
highp float _17382=(_7660<16u) ? _12965 : _24982;
highp float _13422=(_7660<8u) ? _24982 : _17792;
highp float _19692;
if ((_7660 & 1u)==0u)
{
_19692=_21404;
}
else
{
_19692=-_21404;
}
highp float _13280;
if ((_7660 & 2u)==0u)
{
_13280=_17382;
}
else
{
_13280=-_17382;
}
highp float _11977;
if ((_7660 & 4u)==0u)
{
_11977=_13422;
}
else
{
_11977=-_13422;
}
highp float _24252=_7613+(_10987.x*(((_19692+_13280)+_11977)-_7613));
highp uint _24493=_10306.z;
highp uint _14004=((_24493+_14533)*747796405u)+2891336453u;
highp uint _17258=((_14004 >> ((_14004 >> 28u)+4u)) ^ _14004)*277803737u;
highp uint _7661=((_17258 >> 22u) ^ _17258) >> 27u;
highp float _21405=(_7661<24u) ? _15511 : _24981;
highp float _17383=(_7661<16u) ? _24981 : _24982;
highp float _13423=(_7661<8u) ? _24982 : _17792;
highp float _19693;
if ((_7661 & 1u)==0u)
{
_19693=_21405;
}
else
{
_19693=-_21405;
}
highp float _13281;
if ((_7661 & 2u)==0u)
{
_13281=_17383;
}
else
{
_13281=-_17383;
}
highp float _11026;
if ((_7661 & 4u)==0u)
{
_11026=_13423;
}
else
{
_11026=-_13423;
}
highp float _7614=(_19693+_13281)+_11026;
highp uint _18268=_10306.w;
highp uint _14005=((_18268+_14533)*747796405u)+2891336453u;
highp uint _17259=((_14005 >> ((_14005 >> 28u)+4u)) ^ _14005)*277803737u;
highp uint _7662=((_17259 >> 22u) ^ _17259) >> 27u;
highp float _21406=(_7662<24u) ? _24980 : _24981;
highp float _17384=(_7662<16u) ? _24981 : _24982;
highp float _13424=(_7662<8u) ? _24982 : _17792;
highp float _19694;
if ((_7662 & 1u)==0u)
{
_19694=_21406;
}
else
{
_19694=-_21406;
}
highp float _13282;
if ((_7662 & 2u)==0u)
{
_13282=_17384;
}
else
{
_13282=-_17384;
}
highp float _11978;
if ((_7662 & 4u)==0u)
{
_11978=_13424;
}
else
{
_11978=-_13424;
}
highp float _15696=_24250+(_10987.y*((_7612+(_10987.x*(((_19690+_13278)+_11976)-_7612)))-_24250));
highp float _15598=_15696+(_10987.z*((_24252+(_10987.y*((_7614+(_10987.x*(((_19694+_13282)+_11978)-_7614)))-_24252)))-_15696));
highp float _8873=_17792-1.0;
highp uint _14008=((_24976+_9387)*747796405u)+2891336453u;
highp uint _17260=((_14008 >> ((_14008 >> 28u)+4u)) ^ _14008)*277803737u;
highp uint _7663=((_17260 >> 22u) ^ _17260) >> 27u;
highp float _21407=(_7663<24u) ? _15511 : _12965;
highp float _17385=(_7663<16u) ? _12965 : _12966;
highp float _13425=(_7663<8u) ? _12966 : _8873;
highp float _19695;
if ((_7663 & 1u)==0u)
{
_19695=_21407;
}
else
{
_19695=-_21407;
}
highp float _13283;
if ((_7663 & 2u)==0u)
{
_13283=_17385;
}
else
{
_13283=-_17385;
}
highp float _11915;
if ((_7663 & 4u)==0u)
{
_11915=_13425;
}
else
{
_11915=-_13425;
}
highp float _18627=(_19695+_13283)+_11915;
highp uint _14009=((_18265+_9387)*747796405u)+2891336453u;
highp uint _17261=((_14009 >> ((_14009 >> 28u)+4u)) ^ _14009)*277803737u;
highp uint _7666=((_17261 >> 22u) ^ _17261) >> 27u;
highp float _21408=(_7666<24u) ? _24980 : _12965;
highp float _17386=(_7666<16u) ? _12965 : _12966;
highp float _13426=(_7666<8u) ? _12966 : _8873;
highp float _19697;
if ((_7666 & 1u)==0u)
{
_19697=_21408;
}
else
{
_19697=-_21408;
}
highp float _13284;
if ((_7666 & 2u)==0u)
{
_13284=_17386;
}
else
{
_13284=-_17386;
}
highp float _11979;
if ((_7666 & 4u)==0u)
{
_11979=_13426;
}
else
{
_11979=-_13426;
}
highp float _16195=_18627+(_10987.x*(((_19697+_13284)+_11979)-_18627));
highp uint _14010=((_24491+_9387)*747796405u)+2891336453u;
highp uint _17262=((_14010 >> ((_14010 >> 28u)+4u)) ^ _14010)*277803737u;
highp uint _7667=((_17262 >> 22u) ^ _17262) >> 27u;
highp float _21409=(_7667<24u) ? _15511 : _24981;
highp float _17387=(_7667<16u) ? _24981 : _12966;
highp float _13427=(_7667<8u) ? _12966 : _8873;
highp float _19698;
if ((_7667 & 1u)==0u)
{
_19698=_21409;
}
else
{
_19698=-_21409;
}
highp float _13285;
if ((_7667 & 2u)==0u)
{
_13285=_17387;
}
else
{
_13285=-_17387;
}
highp float _11916;
if ((_7667 & 4u)==0u)
{
_11916=_13427;
}
else
{
_11916=-_13427;
}
highp float _18628=(_19698+_13285)+_11916;
highp uint _14011=((_18266+_9387)*747796405u)+2891336453u;
highp uint _17263=((_14011 >> ((_14011 >> 28u)+4u)) ^ _14011)*277803737u;
highp uint _7668=((_17263 >> 22u) ^ _17263) >> 27u;
highp float _21410=(_7668<24u) ? _24980 : _24981;
highp float _17388=(_7668<16u) ? _24981 : _12966;
highp float _13428=(_7668<8u) ? _12966 : _8873;
highp float _19699;
if ((_7668 & 1u)==0u)
{
_19699=_21410;
}
else
{
_19699=-_21410;
}
highp float _13286;
if ((_7668 & 2u)==0u)
{
_13286=_17388;
}
else
{
_13286=-_17388;
}
highp float _11980;
if ((_7668 & 4u)==0u)
{
_11980=_13428;
}
else
{
_11980=-_13428;
}
highp uint _14012=((_24492+_9387)*747796405u)+2891336453u;
highp uint _17264=((_14012 >> ((_14012 >> 28u)+4u)) ^ _14012)*277803737u;
highp uint _7669=((_17264 >> 22u) ^ _17264) >> 27u;
highp float _21411=(_7669<24u) ? _15511 : _12965;
highp float _17389=(_7669<16u) ? _12965 : _24982;
highp float _13429=(_7669<8u) ? _24982 : _8873;
highp float _19700;
if ((_7669 & 1u)==0u)
{
_19700=_21411;
}
else
{
_19700=-_21411;
}
highp float _13287;
if ((_7669 & 2u)==0u)
{
_13287=_17389;
}
else
{
_13287=-_17389;
}
highp float _11917;
if ((_7669 & 4u)==0u)
{
_11917=_13429;
}
else
{
_11917=-_13429;
}
highp float _18629=(_19700+_13287)+_11917;
highp uint _14013=((_18267+_9387)*747796405u)+2891336453u;
highp uint _17265=((_14013 >> ((_14013 >> 28u)+4u)) ^ _14013)*277803737u;
highp uint _7670=((_17265 >> 22u) ^ _17265) >> 27u;
highp float _21412=(_7670<24u) ? _24980 : _12965;
highp float _17390=(_7670<16u) ? _12965 : _24982;
highp float _13430=(_7670<8u) ? _24982 : _8873;
highp float _19701;
if ((_7670 & 1u)==0u)
{
_19701=_21412;
}
else
{
_19701=-_21412;
}
highp float _13288;
if ((_7670 & 2u)==0u)
{
_13288=_17390;
}
else
{
_13288=-_17390;
}
highp float _11981;
if ((_7670 & 4u)==0u)
{
_11981=_13430;
}
else
{
_11981=-_13430;
}
highp float _16198=_18629+(_10987.x*(((_19701+_13288)+_11981)-_18629));
highp uint _14014=((_24493+_9387)*747796405u)+2891336453u;
highp uint _17266=((_14014 >> ((_14014 >> 28u)+4u)) ^ _14014)*277803737u;
highp uint _7671=((_17266 >> 22u) ^ _17266) >> 27u;
highp float _21413=(_7671<24u) ? _15511 : _24981;
highp float _17391=(_7671<16u) ? _24981 : _24982;
highp float _13431=(_7671<8u) ? _24982 : _8873;
highp float _19702;
if ((_7671 & 1u)==0u)
{
_19702=_21413;
}
else
{
_19702=-_21413;
}
highp float _13289;
if ((_7671 & 2u)==0u)
{
_13289=_17391;
}
else
{
_13289=-_17391;
}
highp float _11918;
if ((_7671 & 4u)==0u)
{
_11918=_13431;
}
else
{
_11918=-_13431;
}
highp float _18630=(_19702+_13289)+_11918;
highp uint _14015=((_18268+_9387)*747796405u)+2891336453u;
highp uint _17267=((_14015 >> ((_14015 >> 28u)+4u)) ^ _14015)*277803737u;
highp uint _7672=((_17267 >> 22u) ^ _17267) >> 27u;
highp float _21414=(_7672<24u) ? _24980 : _24981;
highp float _17392=(_7672<16u) ? _24981 : _24982;
highp float _13432=(_7672<8u) ? _24982 : _8873;
highp float _19703;
if ((_7672 & 1u)==0u)
{
_19703=_21414;
}
else
{
_19703=-_21414;
}
highp float _13290;
if ((_7672 & 2u)==0u)
{
_13290=_17392;
}
else
{
_13290=-_17392;
}
highp float _11982;
if ((_7672 & 4u)==0u)
{
_11982=_13432;
}
else
{
_11982=-_13432;
}
highp float _15698=_16195+(_10987.y*((_18628+(_10987.x*(((_19699+_13286)+_11980)-_18628)))-_16195));
_20115=_16306+(_17115*(_15598+((((_17792*_17792)*_17792)*((_17792*((_17792*6.0)-15.0))+1e+01))*((_15698+(_10987.z*((_16198+(_10987.y*((_18630+(_10987.x*(((_19703+_13290)+_11982)-_18630)))-_16198)))-_15698)))-_15598))));
_20191=_13137+(_17115*_17115);
_12916=_17115*_20824;
_7678=_15823*_11616;
}
highp float _19245=((pow(clamp((0.5*(_16306/sqrt(_13137)))+0.5,0.0,1.0),max(P.n5_gamma,0.01))-0.5)*(1.0+P.n5_contrast))+0.5;
vec3 _24910=P.n7_scale;
highp vec3 hp_copy_24910=_24910;
vec3 _24371=P.n7_rotation;
highp vec3 hp_copy_24371=_24371;
highp vec3 _9553=radians(hp_copy_24371);
highp float _15025=_9553.x;
highp float _16191=cos(_15025);
highp float _6401=sin(_15025);
highp float _18358=_9553.y;
highp float _18576=cos(_18358);
highp float _6402=sin(_18358);
highp float _18359=_9553.z;
highp float _18577=cos(_18359);
highp float _6403=sin(_18359);
highp vec3 _6535=(((mat3(vec3(1.0,0.0,0.0),vec3(0.0,_16191,-_6401),vec3(0.0,_6401,_16191))*mat3(vec3(_18576,0.0,_6402),vec3(0.0,1.0,0.0),vec3(-_6402,0.0,_18576)))*mat3(vec3(_18577,-_6403,0.0),vec3(_6403,_18577,0.0),vec3(0.0,0.0,1.0)))*(_8223-P.n7_translation))/(max(abs(hp_copy_24910),vec3(1e-06))*((step(vec3(0.0),hp_copy_24910)*2.0)-vec3(1.0)));
highp float _19337=fract(P.n8_phase);
highp uint _22565=uint(int(floor(P.n8_seed)));
highp uint _9860=uint(clamp(floor(P.n8_loopCells+0.5),1.0,65536.0));
highp int _20738=int(clamp(floor(P.n8_octaves+0.5),1.0,16.0));
highp float _20825=clamp(P.n8_omega,0.0,1.0);
highp float _11617=clamp(P.n8_lacunarity,1.0,8.0);
int _9828;
highp float _13138;
highp float _15824;
highp float _16307;
highp float _17116;
_13138=0.0;
_16307=0.0;
_17116=1.0;
_15824=1.0;
_9828=0;
highp float _7698;
highp float _12917;
highp float _20116;
highp float _20194;
for (; _9828<16; _13138=_20194,_16307=_20116,_17116=_12917,_15824=_7698,_9828++)
{
if (_9828>=_20738)
{
break;
}
uint _7750=uint(_9828);
highp uint hp_copy_7750=_7750;
highp uint _18117=_9860 << _7750;
highp uint _8558=(_22565*747796405u)+2891336453u;
highp uint _17268=((_8558 >> ((_8558 >> 28u)+4u)) ^ _8558)*277803737u;
highp uint _14016=((((_17268 >> 22u) ^ _17268)+(0u | hp_copy_7750))*747796405u)+2891336453u;
highp uint _17269=((_14016 >> ((_14016 >> 28u)+4u)) ^ _14016)*277803737u;
highp vec3 _24509=_6535*_15824;
highp float _14018=_19337*float(_18117);
highp vec3 _23079=floor(_24509);
highp vec3 _21415=_24509-_23079;
highp uvec3 _19224=uvec3(ivec3(_23079));
highp float _17531=floor(_14018);
highp float _17793=_14018-_17531;
highp uint _14534=uint(_17531) % _18117;
highp uint _9388=(_14534+1u) % _18117;
highp uint _17078=((_17269 >> 22u) ^ _17269)+_19224.x;
highp uint _14019=(_17078*747796405u)+2891336453u;
highp uint _17270=((_14019 >> ((_14019 >> 28u)+4u)) ^ _14019)*277803737u;
highp uint _14020=((_17078+1u)*747796405u)+2891336453u;
highp uint _17271=((_14020 >> ((_14020 >> 28u)+4u)) ^ _14020)*277803737u;
highp uint _13041=_19224.y;
highp uint _24315=((_17270 >> 22u) ^ _17270)+_13041;
highp uint _14021=(_24315*747796405u)+2891336453u;
highp uint _17272=((_14021 >> ((_14021 >> 28u)+4u)) ^ _14021)*277803737u;
highp uint _21246=((_17271 >> 22u) ^ _17271)+_13041;
highp uint _14022=(_21246*747796405u)+2891336453u;
highp uint _17273=((_14022 >> ((_14022 >> 28u)+4u)) ^ _14022)*277803737u;
highp uint _14023=((_24315+1u)*747796405u)+2891336453u;
highp uint _17274=((_14023 >> ((_14023 >> 28u)+4u)) ^ _14023)*277803737u;
highp uint _14024=((_21246+1u)*747796405u)+2891336453u;
highp uint _17275=((_14024 >> ((_14024 >> 28u)+4u)) ^ _14024)*277803737u;
highp uvec4 _9319=uvec4((_17272 >> 22u) ^ _17272,(_17273 >> 22u) ^ _17273,(_17274 >> 22u) ^ _17274,(_17275 >> 22u) ^ _17275);
highp uint _17497=_19224.z;
highp uint _10656=_9319.x+_17497;
highp uint _14025=(_10656*747796405u)+2891336453u;
highp uint _17276=((_14025 >> ((_14025 >> 28u)+4u)) ^ _14025)*277803737u;
highp uint _24316=_9319.y+_17497;
highp uint _14026=(_24316*747796405u)+2891336453u;
highp uint _17277=((_14026 >> ((_14026 >> 28u)+4u)) ^ _14026)*277803737u;
highp uint _24318=_9319.z+_17497;
highp uint _14027=(_24318*747796405u)+2891336453u;
highp uint _17278=((_14027 >> ((_14027 >> 28u)+4u)) ^ _14027)*277803737u;
highp uint _24319=_9319.w+_17497;
highp uint _14028=(_24319*747796405u)+2891336453u;
highp uint _17279=((_14028 >> ((_14028 >> 28u)+4u)) ^ _14028)*277803737u;
highp uvec4 _21249=uvec4((_17276 >> 22u) ^ _17276,(_17277 >> 22u) ^ _17277,(_17278 >> 22u) ^ _17278,(_17279 >> 22u) ^ _17279);
highp uint _14029=((_10656+1u)*747796405u)+2891336453u;
highp uint _17280=((_14029 >> ((_14029 >> 28u)+4u)) ^ _14029)*277803737u;
highp uint _14030=((_24316+1u)*747796405u)+2891336453u;
highp uint _17281=((_14030 >> ((_14030 >> 28u)+4u)) ^ _14030)*277803737u;
highp uint _14031=((_24318+1u)*747796405u)+2891336453u;
highp uint _17282=((_14031 >> ((_14031 >> 28u)+4u)) ^ _14031)*277803737u;
highp uint _14032=((_24319+1u)*747796405u)+2891336453u;
highp uint _17286=((_14032 >> ((_14032 >> 28u)+4u)) ^ _14032)*277803737u;
highp uvec4 _10307=uvec4((_17280 >> 22u) ^ _17280,(_17281 >> 22u) ^ _17281,(_17282 >> 22u) ^ _17282,(_17286 >> 22u) ^ _17286);
highp float _15512=_21415.x;
highp float _12967=_21415.y;
highp float _12968=_21415.z;
highp vec3 _10988=vec3(((_15512*_15512)*_15512)*((_15512*((_15512*6.0)-15.0))+1e+01),((_12967*_12967)*_12967)*((_12967*((_12967*6.0)-15.0))+1e+01),((_12968*_12968)*_12968)*((_12968*((_12968*6.0)-15.0))+1e+01));
highp uint _24983=_21249.x;
highp uint _14033=((_24983+_14534)*747796405u)+2891336453u;
highp uint _17287=((_14033 >> ((_14033 >> 28u)+4u)) ^ _14033)*277803737u;
highp uint _7675=((_17287 >> 22u) ^ _17287) >> 27u;
highp float _21416=(_7675<24u) ? _15512 : _12967;
highp float _17393=(_7675<16u) ? _12967 : _12968;
highp float _13433=(_7675<8u) ? _12968 : _17793;
highp float _19704;
if ((_7675 & 1u)==0u)
{
_19704=_21416;
}
else
{
_19704=-_21416;
}
highp float _13291;
if ((_7675 & 2u)==0u)
{
_13291=_17393;
}
else
{
_13291=-_17393;
}
highp float _11027;
if ((_7675 & 4u)==0u)
{
_11027=_13433;
}
else
{
_11027=-_13433;
}
highp float _7615=(_19704+_13291)+_11027;
highp uint _18269=_21249.y;
highp uint _14034=((_18269+_14534)*747796405u)+2891336453u;
highp uint _17288=((_14034 >> ((_14034 >> 28u)+4u)) ^ _14034)*277803737u;
highp float _24984=_15512-1.0;
highp uint _22603=((_17288 >> 22u) ^ _17288) >> 27u;
highp float _21417=(_22603<24u) ? _24984 : _12967;
highp float _17394=(_22603<16u) ? _12967 : _12968;
highp float _13434=(_22603<8u) ? _12968 : _17793;
highp float _19705;
if ((_22603 & 1u)==0u)
{
_19705=_21417;
}
else
{
_19705=-_21417;
}
highp float _13292;
if ((_22603 & 2u)==0u)
{
_13292=_17394;
}
else
{
_13292=-_17394;
}
highp float _11028;
if ((_22603 & 4u)==0u)
{
_11028=_13434;
}
else
{
_11028=-_13434;
}
highp float _24253=_7615+(_10988.x*(((_19705+_13292)+_11028)-_7615));
highp uint _24494=_21249.z;
highp uint _14035=((_24494+_14534)*747796405u)+2891336453u;
highp uint _17289=((_14035 >> ((_14035 >> 28u)+4u)) ^ _14035)*277803737u;
highp float _24985=_12967-1.0;
highp uint _22604=((_17289 >> 22u) ^ _17289) >> 27u;
highp float _21418=(_22604<24u) ? _15512 : _24985;
highp float _17395=(_22604<16u) ? _24985 : _12968;
highp float _13435=(_22604<8u) ? _12968 : _17793;
highp float _19706;
if ((_22604 & 1u)==0u)
{
_19706=_21418;
}
else
{
_19706=-_21418;
}
highp float _13293;
if ((_22604 & 2u)==0u)
{
_13293=_17395;
}
else
{
_13293=-_17395;
}
highp float _11029;
if ((_22604 & 4u)==0u)
{
_11029=_13435;
}
else
{
_11029=-_13435;
}
highp float _7616=(_19706+_13293)+_11029;
highp uint _18270=_21249.w;
highp uint _14036=((_18270+_14534)*747796405u)+2891336453u;
highp uint _17290=((_14036 >> ((_14036 >> 28u)+4u)) ^ _14036)*277803737u;
highp uint _7681=((_17290 >> 22u) ^ _17290) >> 27u;
highp float _21419=(_7681<24u) ? _24984 : _24985;
highp float _17396=(_7681<16u) ? _24985 : _12968;
highp float _13436=(_7681<8u) ? _12968 : _17793;
highp float _19713;
if ((_7681 & 1u)==0u)
{
_19713=_21419;
}
else
{
_19713=-_21419;
}
highp float _13294;
if ((_7681 & 2u)==0u)
{
_13294=_17396;
}
else
{
_13294=-_17396;
}
highp float _11983;
if ((_7681 & 4u)==0u)
{
_11983=_13436;
}
else
{
_11983=-_13436;
}
highp uint _24495=_10307.x;
highp uint _14037=((_24495+_14534)*747796405u)+2891336453u;
highp uint _17291=((_14037 >> ((_14037 >> 28u)+4u)) ^ _14037)*277803737u;
highp float _24986=_12968-1.0;
highp uint _22605=((_17291 >> 22u) ^ _17291) >> 27u;
highp float _21420=(_22605<24u) ? _15512 : _12967;
highp float _17397=(_22605<16u) ? _12967 : _24986;
highp float _13437=(_22605<8u) ? _24986 : _17793;
highp float _19714;
if ((_22605 & 1u)==0u)
{
_19714=_21420;
}
else
{
_19714=-_21420;
}
highp float _13295;
if ((_22605 & 2u)==0u)
{
_13295=_17397;
}
else
{
_13295=-_17397;
}
highp float _11030;
if ((_22605 & 4u)==0u)
{
_11030=_13437;
}
else
{
_11030=-_13437;
}
highp float _7617=(_19714+_13295)+_11030;
highp uint _18271=_10307.y;
highp uint _14038=((_18271+_14534)*747796405u)+2891336453u;
highp uint _17292=((_14038 >> ((_14038 >> 28u)+4u)) ^ _14038)*277803737u;
highp uint _7682=((_17292 >> 22u) ^ _17292) >> 27u;
highp float _21421=(_7682<24u) ? _24984 : _12967;
highp float _17398=(_7682<16u) ? _12967 : _24986;
highp float _13438=(_7682<8u) ? _24986 : _17793;
highp float _19715;
if ((_7682 & 1u)==0u)
{
_19715=_21421;
}
else
{
_19715=-_21421;
}
highp float _13296;
if ((_7682 & 2u)==0u)
{
_13296=_17398;
}
else
{
_13296=-_17398;
}
highp float _11984;
if ((_7682 & 4u)==0u)
{
_11984=_13438;
}
else
{
_11984=-_13438;
}
highp float _24255=_7617+(_10988.x*(((_19715+_13296)+_11984)-_7617));
highp uint _24496=_10307.z;
highp uint _14039=((_24496+_14534)*747796405u)+2891336453u;
highp uint _17293=((_14039 >> ((_14039 >> 28u)+4u)) ^ _14039)*277803737u;
highp uint _7683=((_17293 >> 22u) ^ _17293) >> 27u;
highp float _21422=(_7683<24u) ? _15512 : _24985;
highp float _17399=(_7683<16u) ? _24985 : _24986;
highp float _13439=(_7683<8u) ? _24986 : _17793;
highp float _19716;
if ((_7683 & 1u)==0u)
{
_19716=_21422;
}
else
{
_19716=-_21422;
}
highp float _13297;
if ((_7683 & 2u)==0u)
{
_13297=_17399;
}
else
{
_13297=-_17399;
}
highp float _11031;
if ((_7683 & 4u)==0u)
{
_11031=_13439;
}
else
{
_11031=-_13439;
}
highp float _7618=(_19716+_13297)+_11031;
highp uint _18272=_10307.w;
highp uint _14040=((_18272+_14534)*747796405u)+2891336453u;
highp uint _17294=((_14040 >> ((_14040 >> 28u)+4u)) ^ _14040)*277803737u;
highp uint _7684=((_17294 >> 22u) ^ _17294) >> 27u;
highp float _21423=(_7684<24u) ? _24984 : _24985;
highp float _17400=(_7684<16u) ? _24985 : _24986;
highp float _13440=(_7684<8u) ? _24986 : _17793;
highp float _19717;
if ((_7684 & 1u)==0u)
{
_19717=_21423;
}
else
{
_19717=-_21423;
}
highp float _13298;
if ((_7684 & 2u)==0u)
{
_13298=_17400;
}
else
{
_13298=-_17400;
}
highp float _11985;
if ((_7684 & 4u)==0u)
{
_11985=_13440;
}
else
{
_11985=-_13440;
}
highp float _15700=_24253+(_10988.y*((_7616+(_10988.x*(((_19713+_13294)+_11983)-_7616)))-_24253));
highp float _15599=_15700+(_10988.z*((_24255+(_10988.y*((_7618+(_10988.x*(((_19717+_13298)+_11985)-_7618)))-_24255)))-_15700));
highp float _8874=_17793-1.0;
highp uint _14041=((_24983+_9388)*747796405u)+2891336453u;
highp uint _17295=((_14041 >> ((_14041 >> 28u)+4u)) ^ _14041)*277803737u;
highp uint _7685=((_17295 >> 22u) ^ _17295) >> 27u;
highp float _21424=(_7685<24u) ? _15512 : _12967;
highp float _17401=(_7685<16u) ? _12967 : _12968;
highp float _13441=(_7685<8u) ? _12968 : _8874;
highp float _19718;
if ((_7685 & 1u)==0u)
{
_19718=_21424;
}
else
{
_19718=-_21424;
}
highp float _13299;
if ((_7685 & 2u)==0u)
{
_13299=_17401;
}
else
{
_13299=-_17401;
}
highp float _11919;
if ((_7685 & 4u)==0u)
{
_11919=_13441;
}
else
{
_11919=-_13441;
}
highp float _18631=(_19718+_13299)+_11919;
highp uint _14042=((_18269+_9388)*747796405u)+2891336453u;
highp uint _17296=((_14042 >> ((_14042 >> 28u)+4u)) ^ _14042)*277803737u;
highp uint _7686=((_17296 >> 22u) ^ _17296) >> 27u;
highp float _21425=(_7686<24u) ? _24984 : _12967;
highp float _17402=(_7686<16u) ? _12967 : _12968;
highp float _13442=(_7686<8u) ? _12968 : _8874;
highp float _19719;
if ((_7686 & 1u)==0u)
{
_19719=_21425;
}
else
{
_19719=-_21425;
}
highp float _13300;
if ((_7686 & 2u)==0u)
{
_13300=_17402;
}
else
{
_13300=-_17402;
}
highp float _11986;
if ((_7686 & 4u)==0u)
{
_11986=_13442;
}
else
{
_11986=-_13442;
}
highp float _16199=_18631+(_10988.x*(((_19719+_13300)+_11986)-_18631));
highp uint _14043=((_24494+_9388)*747796405u)+2891336453u;
highp uint _17297=((_14043 >> ((_14043 >> 28u)+4u)) ^ _14043)*277803737u;
highp uint _7688=((_17297 >> 22u) ^ _17297) >> 27u;
highp float _21426=(_7688<24u) ? _15512 : _24985;
highp float _17403=(_7688<16u) ? _24985 : _12968;
highp float _13443=(_7688<8u) ? _12968 : _8874;
highp float _19720;
if ((_7688 & 1u)==0u)
{
_19720=_21426;
}
else
{
_19720=-_21426;
}
highp float _13301;
if ((_7688 & 2u)==0u)
{
_13301=_17403;
}
else
{
_13301=-_17403;
}
highp float _11920;
if ((_7688 & 4u)==0u)
{
_11920=_13443;
}
else
{
_11920=-_13443;
}
highp float _18632=(_19720+_13301)+_11920;
highp uint _14044=((_18270+_9388)*747796405u)+2891336453u;
highp uint _17298=((_14044 >> ((_14044 >> 28u)+4u)) ^ _14044)*277803737u;
highp uint _7689=((_17298 >> 22u) ^ _17298) >> 27u;
highp float _21427=(_7689<24u) ? _24984 : _24985;
highp float _17404=(_7689<16u) ? _24985 : _12968;
highp float _13444=(_7689<8u) ? _12968 : _8874;
highp float _19721;
if ((_7689 & 1u)==0u)
{
_19721=_21427;
}
else
{
_19721=-_21427;
}
highp float _13302;
if ((_7689 & 2u)==0u)
{
_13302=_17404;
}
else
{
_13302=-_17404;
}
highp float _11987;
if ((_7689 & 4u)==0u)
{
_11987=_13444;
}
else
{
_11987=-_13444;
}
highp uint _14045=((_24495+_9388)*747796405u)+2891336453u;
highp uint _17300=((_14045 >> ((_14045 >> 28u)+4u)) ^ _14045)*277803737u;
highp uint _7690=((_17300 >> 22u) ^ _17300) >> 27u;
highp float _21428=(_7690<24u) ? _15512 : _12967;
highp float _17405=(_7690<16u) ? _12967 : _24986;
highp float _13445=(_7690<8u) ? _24986 : _8874;
highp float _19722;
if ((_7690 & 1u)==0u)
{
_19722=_21428;
}
else
{
_19722=-_21428;
}
highp float _13303;
if ((_7690 & 2u)==0u)
{
_13303=_17405;
}
else
{
_13303=-_17405;
}
highp float _11921;
if ((_7690 & 4u)==0u)
{
_11921=_13445;
}
else
{
_11921=-_13445;
}
highp float _18633=(_19722+_13303)+_11921;
highp uint _14046=((_18271+_9388)*747796405u)+2891336453u;
highp uint _17301=((_14046 >> ((_14046 >> 28u)+4u)) ^ _14046)*277803737u;
highp uint _7691=((_17301 >> 22u) ^ _17301) >> 27u;
highp float _21429=(_7691<24u) ? _24984 : _12967;
highp float _17412=(_7691<16u) ? _12967 : _24986;
highp float _13446=(_7691<8u) ? _24986 : _8874;
highp float _19723;
if ((_7691 & 1u)==0u)
{
_19723=_21429;
}
else
{
_19723=-_21429;
}
highp float _13304;
if ((_7691 & 2u)==0u)
{
_13304=_17412;
}
else
{
_13304=-_17412;
}
highp float _11988;
if ((_7691 & 4u)==0u)
{
_11988=_13446;
}
else
{
_11988=-_13446;
}
highp float _16201=_18633+(_10988.x*(((_19723+_13304)+_11988)-_18633));
highp uint _14047=((_24496+_9388)*747796405u)+2891336453u;
highp uint _17302=((_14047 >> ((_14047 >> 28u)+4u)) ^ _14047)*277803737u;
highp uint _7692=((_17302 >> 22u) ^ _17302) >> 27u;
highp float _21430=(_7692<24u) ? _15512 : _24985;
highp float _17413=(_7692<16u) ? _24985 : _24986;
highp float _13447=(_7692<8u) ? _24986 : _8874;
highp float _19724;
if ((_7692 & 1u)==0u)
{
_19724=_21430;
}
else
{
_19724=-_21430;
}
highp float _13305;
if ((_7692 & 2u)==0u)
{
_13305=_17413;
}
else
{
_13305=-_17413;
}
highp float _11922;
if ((_7692 & 4u)==0u)
{
_11922=_13447;
}
else
{
_11922=-_13447;
}
highp float _18634=(_19724+_13305)+_11922;
highp uint _14048=((_18272+_9388)*747796405u)+2891336453u;
highp uint _17303=((_14048 >> ((_14048 >> 28u)+4u)) ^ _14048)*277803737u;
highp uint _7693=((_17303 >> 22u) ^ _17303) >> 27u;
highp float _21431=(_7693<24u) ? _24984 : _24985;
highp float _17414=(_7693<16u) ? _24985 : _24986;
highp float _13448=(_7693<8u) ? _24986 : _8874;
highp float _19725;
if ((_7693 & 1u)==0u)
{
_19725=_21431;
}
else
{
_19725=-_21431;
}
highp float _13306;
if ((_7693 & 2u)==0u)
{
_13306=_17414;
}
else
{
_13306=-_17414;
}
highp float _11989;
if ((_7693 & 4u)==0u)
{
_11989=_13448;
}
else
{
_11989=-_13448;
}
highp float _15702=_16199+(_10988.y*((_18632+(_10988.x*(((_19721+_13302)+_11987)-_18632)))-_16199));
_20116=_16307+(_17116*(_15599+((((_17793*_17793)*_17793)*((_17793*((_17793*6.0)-15.0))+1e+01))*((_15702+(_10988.z*((_16201+(_10988.y*((_18634+(_10988.x*(((_19725+_13306)+_11989)-_18634)))-_16201)))-_15702)))-_15599))));
_20194=_13138+(_17116*_17116);
_12917=_17116*_20825;
_7698=_15824*_11617;
}
highp float _19246=((pow(clamp((0.5*(_16307/sqrt(_13138)))+0.5,0.0,1.0),max(P.n8_gamma,0.01))-0.5)*(1.0+P.n8_contrast))+0.5;
float _24911=P.n11_inputMin;
highp float hp_copy_24911=_24911;
float _13307=P.n11_inputMax;
highp float hp_copy_13307=_13307;
highp float _25150=hp_copy_13307-hp_copy_24911;
vec3 _10264=mix(mix(_11530,vec4(vec3(mix(_19245,1.0-_19245,clamp(P.n5_invert,0.0,1.0))*P.n5_power),1.0),vec4(clamp(P.n6_mix,0.0,1.0))),mix(_11530,vec4(vec3(mix(_19246,1.0-_19246,clamp(P.n8_invert,0.0,1.0))*P.n8_power),1.0),vec4(clamp(P.n9_mix,0.0,1.0))),vec4(clamp(P.n10_mix,0.0,1.0))).xyz;
highp vec3 hp_copy_10264=_10264;
vec3 _16395=vec3(_24911);
highp vec3 hp_copy_16395=_16395;
highp vec3 _13524=(hp_copy_10264-hp_copy_16395)/vec3((abs(_25150)<1e-06) ? 1e-06 : _25150);
float _8351=clamp(dot(vec4(mix(vec3(P.n11_outputMin),vec3(P.n11_outputMax),mix(_13524,clamp(_13524,vec3(0.0),vec3(1.0)),vec3(step(0.5,P.n11_clamp)))),_43).xyz,vec3(0.2126,0.7152,0.0722)),0.0,1.0);
highp vec2 _13026=_17759.uv0;
highp float _14893=_13026.x;
vec3 _24243=texture(materialParams_tride_images_0,vec3(_14893,_13026.y,P.n13_layer)).xyz;
vec3 _11005=mix(_24243,vec3(1.0)-_24243,vec3(clamp(P.n13_invert,0.0,1.0)))*P.n13_power;
vec4 _8675;
_8675.x=_11005.x;
_8675.y=_11005.y;
_8675.z=_11005.z;
float _13449=P.n15_rotation.z;
highp float hp_copy_13449=_13449;
highp float _8403=radians(hp_copy_13449);
highp float _12249=cos(_8403);
highp float _6434=sin(_8403);
vec2 _14192=P.n15_scale.xy;
highp vec2 hp_copy_14192=_14192;
highp vec2 _24245=((mat2(vec2(_12249,-_6434),vec2(_6434,_12249))*((vec2(_14893,1.0-_13026.y)-vec2(0.5))-P.n15_translation.xy))/(max(abs(hp_copy_14192),vec2(1e-06))*((step(vec2(0.0),hp_copy_14192)*2.0)-vec2(1.0))))+vec2(0.5);
highp vec2 _6552=vec2(_24245.x,1.0-_24245.y);
float _12152=max(floor(P.n16_polygonSides+0.5),3.0);
highp float hp_copy_12152=_12152;
highp float _16377=6.2831855/hp_copy_12152;
highp float _10838=atan(_6552.y-0.5,_6552.x-0.5);
highp float _24745=1.0-abs(mod(((length(_6552-vec2(0.5))*2.0)*cos(_10838-(_16377*floor((_10838/_16377)+0.5))))*P.n16_repetition,2.0)-1.0);
float _19264=P.n16_gamma;
highp float hp_copy_19264=_19264;
highp float _10367;
if (_19264==1.0)
{
_10367=_24745;
}
else
{
_10367=pow(max(_24745,0.0),max(hp_copy_19264,0.01));
}
vec4 _18856=mix(vec4(P.n18_bg,1.0),mix(vec4(P.n14_bg,1.0),vec4(mix(mix(mix(mix(P.n12_c0,P.n12_c1,vec3(clamp((_8351-P.n12_p0)/max(P.n12_p1-P.n12_p0,1e-06),0.0,1.0))),P.n12_c2,vec3(clamp((_8351-P.n12_p1)/max(P.n12_p2-P.n12_p1,1e-06),0.0,1.0))),P.n12_c3,vec3(clamp((_8351-P.n12_p2)/max(P.n12_p3-P.n12_p2,1e-06),0.0,1.0))),P.n12_c4,vec3(clamp((_8351-P.n12_p3)/max(P.n12_p4-P.n12_p3,1e-06),0.0,1.0))),1.0),vec4(clamp(dot(_8675.xyz,vec3(0.2126,0.7152,0.0722)),0.0,1.0))),vec4(clamp(dot(vec4(mix(P.n17_c0,P.n17_c1,vec3(clamp((clamp(dot(vec4(vec3(mix(_10367,1.0-_10367,clamp(P.n16_invert,0.0,1.0))),1.0).xyz,vec3(0.2126,0.7152,0.0722)),0.0,1.0)-P.n17_p0)/max(P.n17_p1-P.n17_p0,1e-06),0.0,1.0))),1.0).xyz,vec3(0.2126,0.7152,0.0722)),0.0,1.0)));
vec3 _10984=max(_18856.xyz,vec3(0.0))*P.emissiveStrength;
MaterialInputs _18063=MaterialInputs(vec4(max(_13745.xyz,vec3(0.0)),P.baseColorFactor.w*_13745.w),P.roughnessFactor,P.metallicFactor,_22241,_22242,vec4(_10984,0.0),_22244,_22245,_22246,_22247,_22248,_22249,_22250,_21855,_6244,_13913);
MaterialInputs _11532=MaterialInputs(_18063.baseColor,_18063.roughness,_18063.metallic,_18063.reflectance,_18063.ambientOcclusion,_18063.emissive,_18063.sheenColor,_18063.sheenRoughness,_18063.iridescence,_18063.iridescenceIor,_18063.iridescenceThickness,_18063.clearCoat,_18063.clearCoatRoughness,_18063.anisotropy,_18063.anisotropyDirection,_18063.normal);
PixelParams _18064=PixelParams(_16,_21,_16,_21,_16,_16);
float _23531=_11532.metallic;
vec3 _12059=_11532.baseColor.xyz;
float _22185=1.0-_23531;
float _18492=_11532.reflectance;
PixelParams _7133=PixelParams(_12059*_22185,_18064.perceptualRoughness,(_12059*_23531)+vec3(((0.16*_18492)*_18492)*_22185),_18064.roughness,_18064.dfg,_18064.energyCompensation);
float _16746=clamp(_11532.roughness,0.089,1.0);
PixelParams _15733=PixelParams(_7133.diffuseColor,_16746,_7133.f0,_16746*_16746,_7133.dfg,_7133.energyCompensation);
highp float _24661=_15733.perceptualRoughness;
highp vec3 _21857=_15733.f0;
vec3 mp_copy_21857=_21857;
vec3 _8360=textureLod(sampler0_iblDFG,vec2(shading_NoV,_24661),0.0).xyz;
PixelParams _20733=PixelParams(_15733.diffuseColor,_24661,_21857,_15733.roughness,_8360,vec3(1.0)+(mp_copy_21857*((1.0/_8360.y)-1.0)));
highp vec3 _11705=vec3((vertex_position.xy*(0.5/vertex_position.w))+vec2(0.5),gl_FragCoord.z);
highp vec2 _7147=_11705.xy;
vec3 _6392=_20733.dfg;
vec3 _12634=_20733.f0;
vec3 _9312=mix(_6392.xxx,_6392.yyy,_12634);
float _9667=_20733.roughness;
float _11453=_9667*_9667;
float _22962=_20733.perceptualRoughness;
vec3 _22987=_20733.energyCompensation;
SSAOInterpolationCache _16412=SSAOInterpolationCache(_26,_7147);
float _7385=evaluateSSAO(_16412);
float _10842=min(_11532.ambientOcclusion,_7385);
float _8389;
if (frameUniforms.bz>0.0)
{
vec3 _9718;
if (frameUniforms.az>0.0)
{
highp vec3 _11354=vec3(_16412.uv,1.0);
highp ivec2 _21365=textureSize(sampler0_ssao,0).xy;
highp ivec2 _16833=ivec2(floor((_11354.xy*vec2(_21365))-vec2(0.5)));
highp ivec2 _18833=_21365-ivec2(1);
highp int _17136=int(_11354.z);
vec3 _24862=texelFetch(sampler0_ssao,ivec3(clamp(_16833+ivec2(0,1),ivec2(0),_18833),_17136),0).xyz;
vec3 _24876=texelFetch(sampler0_ssao,ivec3(clamp(_16833+ivec2(1),ivec2(0),_18833),_17136),0).xyz;
vec3 _24877=texelFetch(sampler0_ssao,ivec3(clamp(_16833+ivec2(1,0),ivec2(0),_18833),_17136),0).xyz;
vec3 _21437=texelFetch(sampler0_ssao,ivec3(clamp(_16833,ivec2(0),_18833),_17136),0).xyz;
vec3 _9815;
_9815.x=dot(vec4(_24862.x,_24876.x,_24877.x,_21437.x),_16412.weights);
_9815.y=dot(vec4(_24862.y,_24876.y,_24877.y,_21437.y),_16412.weights);
_9815.z=dot(vec4(_24862.z,_24876.z,_24877.z,_21437.z),_16412.weights);
_9718=_9815;
}
else
{
_9718=textureLod(sampler0_ssao,vec3(_16412.uv,1.0),0.0).xyz;
}
float _16716=exp2((-3.321928)*_11453);
float _16409=sqrt(1.0-_10842);
float _16410=_16716;
float _16411=dot(normalize((_9718*2.0)-vec3(1.0)),_14577);
_8389=min(1.0,mix(1.0,sphericalCapsIntersection(_16409,_16410,_16411)/(1.0-_16716),smoothstep(0.01,0.09,_9667)));
}
else
{
_8389=1.0;
}
vec3 _17549=_20733.diffuseColor;
vec3 _10943=vec3(0.0)+(((((_9312*textureLod(sampler0_iblSpecular,mix(_14577,shading_normal,vec3(_11453)),(frameUniforms.lz*_22962)*(2.0-_22962)).xyz)*_22987)*_8389)*frameUniforms.kz)+(((_17549*diffuseIrradiance(shading_normal))*((vec3(1.0)-_9312)*_10842))*frameUniforms.kz));
vec3 _12885;
if (RUNTIME_CONFIG_HAS_DIRECTIONAL_LIGHTING)
{
vec3 _16413=_10943;
evaluateDirectionalLight(_11532,_20733,_16413);
vec3 _16446=_16413;
evaluateExtraDirectionalLights(_11532,_20733,_16446);
_12885=_16446;
}
else
{
_12885=_10943;
}
vec3 _19321;
if (RUNTIME_CONFIG_HAS_DYNAMIC_LIGHTING)
{
highp uvec2 _10844=uvec2(_7147*frameUniforms.fz);
uvec3 _23729;
_23729.x=_10844.x;
_23729.y=_10844.y;
highp float _20154=log2((frameUniforms.cz.x*_11705.z)+frameUniforms.cz.y)*frameUniforms.cz.z;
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
uint _24288=mp_copy_9375+mp_copy_16146;
highp int _16320=object_uniforms_flagsChannels & 255;
int mp_copy_16320=_16320;
vec3 _15803;
vec4 _16308;
_16308=_26;
_15803=_12885;
vec4 _13450;
vec3 _14382;
uint _22663;
uint _13139;
for (uint _9999=_9375; _9999<_24288; _13139=_22663,_16308=_13450,_15803=_14382,_9999++)
{
highp uvec4 _20506=froxelRecordUniforms.a[_9999 >> 4u];
highp uint _9331=(_20506[(_9999 >> 2u) & 3u] >> ((_9999 & 3u)*8u)) & 255u;
highp uint _14051=floatBitsToUint(lightsUniforms.a[_9331][3].z);
highp vec3 _10845=lightsUniforms.a[_9331][0].xyz-shading_position;
vec3 _17307=vec4(unpackHalf2x16(floatBitsToUint(lightsUniforms.a[_9331][2].x)),unpackHalf2x16(floatBitsToUint(lightsUniforms.a[_9331][2].y)).x,_43).xyz;
vec4 _18905=_16308;
_18905.x=_17307.x;
_18905.y=_17307.y;
_18905.z=_17307.z;
_13450=_18905;
_13450.w=lightsUniforms.a[_9331][3].y*frameUniforms.x;
highp vec3 _10846=normalize(_10845);
highp float _12970=lightsUniforms.a[_9331][0].w;
float mp_copy_12970=_12970;
highp float _21180=dot(_10845,_10845);
float mp_copy_21180=_21180;
float _8603=mp_copy_21180*mp_copy_12970;
float _18843=clamp(1.0-(_8603*_8603),0.0,1.0);
highp vec3 _12746=shading_position-frameUniforms.b[3].xyz;
highp float _23049=(_18843*_18843)*clamp(frameUniforms.azz.x-(dot(_12746,_12746)*frameUniforms.azz.y),0.0,1.0);
float mp_copy_23049=_23049;
float _8575=mp_copy_23049/max(mp_copy_21180,0.0001);
float _10001;
if (RUNTIME_CONFIG_HAS_DYNAMIC_LIGHTING)
{
highp uint _6571=_14051 & 1u;
float _12501;
if (_6571==1u)
{
highp float _11056=clamp((dot(-lightsUniforms.a[_9331][1].xyz,_10846)*lightsUniforms.a[_9331][2].zw.x)+lightsUniforms.a[_9331][2].zw.y,0.0,1.0);
float mp_copy_11056=_11056;
_12501=_8575*(mp_copy_11056*mp_copy_11056);
}
else
{
_12501=_8575;
}
_10001=_12501;
_22663=_6571;
}
else
{
_10001=_8575;
_22663=_13139;
}
Light _8490=Light(_13450,_10846,_10001,lightsUniforms.a[_9331][0].xyz,clamp(dot(shading_normal,_10846),0.0,1.0),lightsUniforms.a[_9331][1].xyz,_21,_30,(_14051 & 16u)!=0u,_22663,_27,int(floatBitsToUint(lightsUniforms.a[_9331][3].w)));
highp int _22583=_8490.channels;
int mp_copy_22583=_22583;
if ((mp_copy_22583 & mp_copy_16320)==0)
{
_14382=_15803;
continue;
}
bool _16721=_8490.NoL<=0.0;
bool _12887;
if (!_16721)
{
_12887=_8490.attenuation<=0.0;
}
else
{
_12887=_16721;
}
if (_12887)
{
_14382=_15803;
continue;
}
vec3 _14429=_8490.l;
vec3 _22401=normalize(shading_view+_14429);
float _9845=_8490.NoL;
vec3 _6793=cross(shading_normal,_22401);
float _14252=clamp(dot(shading_normal,_22401),0.0,1.0)*_9667;
float _14186=min(_9667/(dot(_6793,_6793)+(_14252*_14252)),453.5);
float _9459=pow(1.0-clamp(dot(_14429,_22401),0.0,1.0),5.0);
_14382=_15803+((((_17549*0.31830987)+(((vec3(_9459)+(_12634*(1.0-_9459)))*((_14186*(_14186*0.31830987))*(0.5/max(mix((2.0*_9845)*shading_NoV,_9845+shading_NoV,_9667),7.7e-06))))*_22987))*_8490.colorIntensity.xyz)*(((_8490.colorIntensity.w*_8490.attenuation)*_9845)*1.0));
}
vec3 _12503;
if (CONFIG_DEBUG_FROXEL_VISUALIZATION)
{
bool _23808=_16146>0u;
bool _12888;
if (_23808)
{
_12888=frameUniforms.gz!=0;
}
else
{
_12888=_23808;
}
vec3 _12502;
if (_12888)
{
_12502=mix(_15803,_2629[clamp(mp_copy_16146,0u,16u)],vec3(0.8));
}
else
{
_12502=_15803;
}
_12503=_12502;
}
else
{
_12503=_15803;
}
_19321=_12503;
}
else
{
_19321=_12885;
}
vec4 _11053=vec4(_19321,1.0);
vec4 _12258=_11532.emissive;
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
