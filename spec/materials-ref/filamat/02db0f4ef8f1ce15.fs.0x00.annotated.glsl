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
const vec3 _1419[17]=vec3[](vec3(0.0),vec3(0.0,0.0,0.1647),vec3(0.0,0.0,0.3647),vec3(0.0,0.0,0.6647),vec3(0.0,0.0,0.9647),vec3(0.0,0.9255,0.9255),vec3(0.0,0.5647,0.0),vec3(0.0,0.7843,0.0),vec3(1.0,1.0,0.0),vec3(0.90588,0.75294,0.0),vec3(1.0,0.5647,0.0),vec3(1.0,0.0,0.0),vec3(0.8392,0.0,0.0),vec3(1.0,0.0,1.0),vec3(0.6,0.3333,0.7882),vec3(1.0),vec3(1.0));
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
vec3 _34;
vec4 _35;
uvec3 _36;
float _37;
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
vec3 j;
float k;
vec3 l;
float m;
vec3 n;
float o;
vec3 p;
vec3 q;
float r;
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
vec3 _18935;
if (CONFIG_STATIC_TEXTURE_TARGET_WORKAROUND)
{
_18935=textureLod(sampler0_iblSpecular,n,frameUniforms.lz).xyz;
}
else
{
_18935=_27;
}
if (frameUniforms.mz[0].x==65504.0)
{
if (CONFIG_STATIC_TEXTURE_TARGET_WORKAROUND)
{
return _18935;
}
else
{
return textureLod(sampler0_iblSpecular,n,frameUniforms.lz).xyz;
}
}
else
{
vec3 _10111;
if (_2)
{
_10111=frameUniforms.mz[0]+(((frameUniforms.mz[1]*n.y)+(frameUniforms.mz[2]*n.z))+(frameUniforms.mz[3]*n.x));
}
else
{
_10111=frameUniforms.mz[0];
}
vec3 _15347;
if (_3)
{
_15347=_10111+(((((frameUniforms.mz[4]*(n.y*n.x))+(frameUniforms.mz[5]*(n.y*n.z)))+(frameUniforms.mz[6]*(((3.0*n.z)*n.z)-1.0)))+(frameUniforms.mz[7]*(n.z*n.x)))+(frameUniforms.mz[8]*((n.x*n.x)-(n.y*n.y))));
}
else
{
_15347=_10111;
}
return max(_15347,vec3(0.0));
}
}
void evaluateDirectionalLight(MaterialInputs material,PixelParams pixel,inout vec3 color)
{
Light _22380=Light(frameUniforms.pz,frameUniforms.nz,1.0,_34,clamp(dot(shading_normal,frameUniforms.nz),0.0,1.0),_34,_32,_31,_31,_30,_28,frameUniforms.ez & 255);
highp int _13010=_22380.channels;
int mp_copy_13010=_13010;
highp int _16361=object_uniforms_flagsChannels & 255;
int mp_copy_16361=_16361;
if ((mp_copy_13010 & mp_copy_16361)==0)
{
return;
}
if (_22380.NoL<=0.0)
{
return;
}
vec3 _16151=_22380.l;
vec3 _17666=normalize(shading_view+_16151);
float _24181=_22380.NoL;
vec3 _15519=cross(shading_normal,_17666);
float _9517=clamp(dot(shading_normal,_17666),0.0,1.0)*pixel.roughness;
float _15908=min(pixel.roughness/(dot(_15519,_15519)+(_9517*_9517)),453.5);
float _11182=pow(1.0-clamp(dot(_16151,_17666),0.0,1.0),5.0);
color += ((((pixel.diffuseColor*0.31830987)+(((vec3(_11182)+(pixel.f0*(1.0-_11182)))*((_15908*(_15908*0.31830987))*(0.5/max(mix((2.0*_24181)*shading_NoV,_24181+shading_NoV,pixel.roughness),7.7e-06))))*pixel.energyCompensation))*_22380.colorIntensity.xyz)*(((_22380.colorIntensity.w*_22380.attenuation)*_24181)*1.0));
}
void evaluateExtraDirectionalLights(MaterialInputs material,PixelParams pixel,inout vec3 color)
{
highp int _14729=object_uniforms_flagsChannels & 255;
int mp_copy_14729=_14729;
if (_4)
{
return;
}
for (int _19509=0; _19509<frameUniforms.hzzz; _19509++)
{
float _23619=clamp(dot(shading_normal,frameUniforms.fzzz[_19509].xyz),0.0,1.0);
highp int _23404=int(frameUniforms.fzzz[_19509].w);
int mp_copy_23404=_23404;
if ((mp_copy_23404 & mp_copy_14729)!=0)
{
if (_23619>0.0)
{
Light _9806=Light(frameUniforms.gzzz[_19509],frameUniforms.fzzz[_19509].xyz,1.0,_5,_23619,_5,_6,_7,_7,_10,_14,_23404);
vec3 _12034=_9806.l;
vec3 _20201=normalize(shading_view+_12034);
float _7645=_9806.NoL;
vec3 _11597=cross(shading_normal,_20201);
float _12052=clamp(dot(shading_normal,_20201),0.0,1.0)*pixel.roughness;
float _11986=min(pixel.roughness/(dot(_11597,_11597)+(_12052*_12052)),453.5);
float _13716=pow(1.0-clamp(dot(_12034,_20201),0.0,1.0),5.0);
color += ((((pixel.diffuseColor*0.31830987)+(((vec3(_13716)+(pixel.f0*(1.0-_13716)))*((_11986*(_11986*0.31830987))*(0.5/max(mix((2.0*_7645)*shading_NoV,_7645+shading_NoV,pixel.roughness),7.7e-06))))*pixel.energyCompensation))*_9806.colorIntensity.xyz)*(((_9806.colorIntensity.w*_9806.attenuation)*_7645)*1.0));
}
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
vec3 _20039=vertex_worldNormal;
highp vec3 hp_copy_20039=_20039;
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
MaterialInputs _18345=MaterialInputs(vec4(1.0),1.0,0.0,0.5,1.0,vec4(0.0,0.0,0.0,1.0),_15,_16,_16,_16,_16,_16,_16,_16,_15);
shading_normal=normalize(hp_copy_20039);
float _6437=dot(shading_normal,shading_view);
shading_NoV=max(_6437,0.0001);
highp float _17240=clamp((length(NodeCtx(vertex_uv01,vec2(0.0),vec3(0.0),vec3(0.0,1.0,0.0),vec3(0.0),vec3(0.0,1.0,0.0),0.0).uv0-vec2(0.5))*2.0)*P.n0_repetition,0.0,1.0);
float _23291=P.n0_gamma;
highp float hp_copy_23291=_23291;
highp float _10367;
if (_23291==1.0)
{
_10367=_17240;
}
else
{
_10367=pow(max(_17240,0.0),max(hp_copy_23291,0.01));
}
float _8351=clamp(dot(vec4(vec3(mix(_10367,1.0-_10367,clamp(P.n0_invert,0.0,1.0))),1.0).xyz,vec3(0.2126,0.7152,0.0722)),0.0,1.0);
vec4 _13745=vec4(mix(P.n1_c0,P.n1_c1,vec3(clamp((_8351-P.n1_p0)/max(P.n1_p1-P.n1_p0,1e-06),0.0,1.0))),1.0);
vec3 _12578=max(_13745.xyz,vec3(0.0));
vec4 _12468=vec4(_12578,P.baseColorFactor.w*_13745.w)*vertex_color;
_12468.w=_12468.w*clamp(dot(mix(vec4(P.n3_bg,1.0),vec4(mix(P.n2_c0,P.n2_c1,vec3(clamp((_8351-P.n2_p0)/max(P.n2_p1-P.n2_p0,1e-06),0.0,1.0))),1.0),vec4(clamp(P.n3_mix,0.0,1.0))).xyz,vec3(0.2126,0.7152,0.0722)),0.0,1.0);
vec3 _18825=_12468.xyz*_12468.w;
vec4 _8673=_12468;
_8673.x=_18825.x;
_8673.y=_18825.y;
_8673.z=_18825.z;
MaterialInputs _18064=MaterialInputs(_8673,P.roughnessFactor,P.metallicFactor,_18345.reflectance,_18345.ambientOcclusion,vec4(_12578*P.emissiveStrength,0.0),_18345.sheenColor,_18345.sheenRoughness,_18345.iridescence,_18345.iridescenceIor,_18345.iridescenceThickness,_18345.clearCoat,_18345.clearCoatRoughness,_18345.anisotropy,_18345.anisotropyDirection);
MaterialInputs _11531=MaterialInputs(_18064.baseColor,_18064.roughness,_18064.metallic,_18064.reflectance,_18064.ambientOcclusion,_18064.emissive,_18064.sheenColor,_18064.sheenRoughness,_18064.iridescence,_18064.iridescenceIor,_18064.iridescenceThickness,_18064.clearCoat,_18064.clearCoatRoughness,_18064.anisotropy,_18064.anisotropyDirection);
PixelParams _18065=PixelParams(_15,_16,_15,_16,_15,_15);
vec3 _8908=_11531.baseColor.xyz/vec3(max(_11531.baseColor.w,6.1035156e-05));
vec4 _22905;
_22905.x=_8908.x;
_22905.y=_8908.y;
_22905.z=_8908.z;
float _22092=1.0-_11531.metallic;
PixelParams _7084=PixelParams(_22905.xyz*_22092,_18065.perceptualRoughness,(_22905.xyz*_11531.metallic)+vec3(((0.16*_11531.reflectance)*_11531.reflectance)*_22092),_18065.roughness,_18065.dfg,_18065.energyCompensation);
float _16744=clamp(_11531.roughness,0.089,1.0);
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
vec3 _10943=vec3(0.0)+(((((_9312*textureLod(sampler0_iblSpecular,mix((shading_normal*(2.0*_6437))-shading_view,shading_normal,vec3(_9667*_9667)),(frameUniforms.lz*_22962)*(2.0-_22962)).xyz)*_23006)*1.0)*frameUniforms.kz)+(((_17549*diffuseIrradiance(shading_normal))*((vec3(1.0)-_9312)*min(_11531.ambientOcclusion,1.0)))*frameUniforms.kz));
vec3 _12885;
if (RUNTIME_CONFIG_HAS_DIRECTIONAL_LIGHTING)
{
vec3 _16409=_10943;
evaluateDirectionalLight(_11531,_18307,_16409);
vec3 _16446=_16409;
evaluateExtraDirectionalLights(_11531,_18307,_16446);
_12885=_16446;
}
else
{
_12885=_10943;
}
vec3 _20480;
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
vec3 _17220=vec4(unpackHalf2x16(floatBitsToUint(lightsUniforms.a[_9331][2].x)),unpackHalf2x16(floatBitsToUint(lightsUniforms.a[_9331][2].y)).x,_37).xyz;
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
float _12501;
if (_6571==1u)
{
highp float _11056=clamp((dot(-lightsUniforms.a[_9331][1].xyz,_10785)*lightsUniforms.a[_9331][2].zw.x)+lightsUniforms.a[_9331][2].zw.y,0.0,1.0);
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
vec3 _12503;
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
vec3 _12502;
if (_12887)
{
_12502=mix(_15803,_1419[clamp(mp_copy_16146,0u,16u)],vec3(0.8));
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
_20480=_12503;
}
else
{
_20480=_12885;
}
vec4 _11357=vec4(_20480*_11531.baseColor.w,_11531.baseColor.w);
highp vec3 _10647=_11531.emissive.xyz*(mix(1.0,frameUniforms.x,_11531.emissive.w)*_11357.w);
vec3 mp_copy_10647=_10647;
vec3 _24591=_11357.xyz+mp_copy_10647;
vec4 _20488=_11357;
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
highp vec3 param=frameUniforms.rzz*(vertex_worldPosition.xyz-frameUniforms.b[3].xyz);
vec4 _16765=fog(param,sampler0_fog);
vec3 _15609=_16765.xyz*fragColor.w;
vec4 _8674=_16765;
_8674.x=_15609.x;
_8674.y=_15609.y;
_8674.z=_15609.z;
vec4 _14553=fragColor;
vec3 _8269=(_14553.xyz*(1.0-_8674.w))+_8674.xyz;
fragColor.x=_8269.x;
fragColor.y=_8269.y;
fragColor.z=_8269.z;
}
}