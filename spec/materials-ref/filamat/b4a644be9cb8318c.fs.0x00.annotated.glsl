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
const vec3 _1061[17]=vec3[](vec3(0.0),vec3(0.0,0.0,0.1647),vec3(0.0,0.0,0.3647),vec3(0.0,0.0,0.6647),vec3(0.0,0.0,0.9647),vec3(0.0,0.9255,0.9255),vec3(0.0,0.5647,0.0),vec3(0.0,0.7843,0.0),vec3(1.0,1.0,0.0),vec3(0.90588,0.75294,0.0),vec3(1.0,0.5647,0.0),vec3(1.0,0.0,0.0),vec3(0.8392,0.0,0.0),vec3(1.0,0.0,1.0),vec3(0.6,0.3333,0.7882),vec3(1.0),vec3(1.0));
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
float _38;
uvec3 _39;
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
float j;
float k;
vec3 l;
float m;
float n;
float o;
float p;
float q;
float r;
float s;
float t;
float u;
float v;
vec3 w;
vec3 x;
vec3 y;
float z;
float az;
float bz;
float cz;
float dz;
vec3 ez;
float fz;
vec3 gz;
float hz;
highp uint iz;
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
uniform mediump sampler2DArray sampler0_ssao;
uniform mediump sampler2D sampler0_iblDFG;
uniform mediump samplerCube sampler0_iblSpecular;
uniform mediump samplerCube sampler0_fog;
in highp vec2 vertex_uv01;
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
highp vec2 _8022=cache.uv;
highp vec3 _10797=vec3(_8022,0.0);
highp ivec2 _20839=textureSize(sampler0_ssao,0).xy;
highp ivec2 _16292=ivec2(floor((_10797.xy*vec2(_20839))-vec2(0.5)));
highp ivec2 _18307=_20839-ivec2(1);
highp int _16610=int(_10797.z);
vec3 _24336=texelFetch(sampler0_ssao,ivec3(clamp(_16292+ivec2(0,1),ivec2(0),_18307),_16610),0).xyz;
vec3 _24337=texelFetch(sampler0_ssao,ivec3(clamp(_16292+ivec2(1),ivec2(0),_18307),_16610),0).xyz;
vec3 _24338=texelFetch(sampler0_ssao,ivec3(clamp(_16292+ivec2(1,0),ivec2(0),_18307),_16610),0).xyz;
vec3 _20876=texelFetch(sampler0_ssao,ivec3(clamp(_16292,ivec2(0),_18307),_16610),0).xyz;
vec4 _10832=vec4(_24336.y,_24337.y,_24338.y,_20876.y);
vec4 _10833=vec4(_24336.z,_24337.z,_24338.z,_20876.z);
vec2 _11819=vec2(_10832.x,_10833.x);
vec4 _16474;
_16474.x=(_11819.x*0.99610895)+(_11819.y*0.0038910506);
vec2 _11820=vec2(_10832.y,_10833.y);
_16474.y=(_11820.x*0.99610895)+(_11820.y*0.0038910506);
vec2 _11821=vec2(_10832.z,_10833.z);
_16474.z=(_11821.x*0.99610895)+(_11821.y*0.0038910506);
vec2 _11822=vec2(_10832.w,_10833.w);
_16474.w=(_11822.x*0.99610895)+(_11822.y*0.0038910506);
highp vec4 _19274=_16474*(-frameUniforms.w);
vec4 mp_copy_19274=_19274;
highp vec2 _20696=fract((cache.uv*vec2(vec3(textureSize(sampler0_ssao,0)).xy))-vec2(0.5));
float _15251=_20696.x;
float _9982=1.0-_15251;
float _24610=_20696.y;
vec4 _15919;
_15919.x=_9982*_24610;
_15919.y=_15251*_24610;
float _6520=1.0-_24610;
_15919.z=_15251*_6520;
_15919.w=_9982*_6520;
vec4 _17579=(vec4(dot(vec3(frameUniforms.a[0].z,frameUniforms.a[1].z,frameUniforms.a[2].z),shading_position)+frameUniforms.a[3].z)-mp_copy_19274)*frameUniforms.az;
highp vec4 hp_copy_17579=_17579;
highp vec4 _7210=max(vec4(6.1035156e-05),vec4(1.0)-(hp_copy_17579*hp_copy_17579))*_15919;
cache.weights=_7210/vec4(((_7210.x+_7210.y)+_7210.z)+_7210.w);
return dot(vec4(_24336.x,_24337.x,_24338.x,_20876.x),cache.weights);
}
else
{
return textureLod(sampler0_ssao,vec3(cache.uv,0.0),0.0).x;
}
}
float sphericalCapsIntersection(float cosCap1,float cosCap2,float cosDistance)
{
float _10946=(((-0.1565827)*cosCap1)+1.570796)*sqrt(1.0-cosCap1);
float _8650=(((-0.1565827)*cosCap2)+1.570796)*sqrt(1.0-cosCap2);
float _20921=abs(cosDistance);
float _9865=(((-0.1565827)*_20921)+1.570796)*sqrt(1.0-_20921);
float _16122;
if (cosDistance>=0.0)
{
_16122=_9865;
}
else
{
_16122=3.1415927-_9865;
}
float _8807;
if (min(_10946,_8650)<=(max(_10946,_8650)-_16122))
{
return 1.0-max(cosCap1,cosCap2);
}
else
{
_8807=_10946+_8650;
if (_8807<=_16122)
{
return 0.0;
}
}
float _20866=abs(_10946-_8650);
float _14115=1.0-clamp((_16122-_20866)/max(_8807-_20866,0.0001),0.0,1.0);
return ((_14115*_14115)*(((-2.0)*_14115)+3.0))*(1.0-max(cosCap1,cosCap2));
}
vec3 diffuseIrradiance(vec3 n)
{
vec3 _21757;
if (CONFIG_STATIC_TEXTURE_TARGET_WORKAROUND)
{
_21757=textureLod(sampler0_iblSpecular,n,frameUniforms.lz).xyz;
}
else
{
_21757=_32;
}
if (frameUniforms.mz[0].x==65504.0)
{
if (CONFIG_STATIC_TEXTURE_TARGET_WORKAROUND)
{
return _21757;
}
else
{
return textureLod(sampler0_iblSpecular,n,frameUniforms.lz).xyz;
}
}
else
{
vec3 _12933;
if (_2)
{
_12933=frameUniforms.mz[0]+(((frameUniforms.mz[1]*n.y)+(frameUniforms.mz[2]*n.z))+(frameUniforms.mz[3]*n.x));
}
else
{
_12933=frameUniforms.mz[0];
}
vec3 _18169;
if (_3)
{
_18169=_12933+(((((frameUniforms.mz[4]*(n.y*n.x))+(frameUniforms.mz[5]*(n.y*n.z)))+(frameUniforms.mz[6]*(((3.0*n.z)*n.z)-1.0)))+(frameUniforms.mz[7]*(n.z*n.x)))+(frameUniforms.mz[8]*((n.x*n.x)-(n.y*n.y))));
}
else
{
_18169=_12933;
}
return max(_18169,vec3(0.0));
}
}
void evaluateDirectionalLight(MaterialInputs material,PixelParams pixel,inout vec3 color)
{
Light _24823=Light(frameUniforms.pz,frameUniforms.nz,1.0,_37,clamp(dot(shading_normal,frameUniforms.nz),0.0,1.0),_37,_36,_35,_35,_34,_33,frameUniforms.ez & 255);
highp int _12272=_24823.channels;
int mp_copy_12272=_12272;
highp int _19183=object_uniforms_flagsChannels & 255;
int mp_copy_19183=_19183;
if ((mp_copy_12272 & mp_copy_19183)==0)
{
return;
}
float _20162=_24823.NoL;
vec3 _12760=_24823.l;
float _15227=1.0-pixel.thickness;
vec3 _6308=pixel.subsurfaceColor*((mix(((_20162*pixel.thickness)+_15227)*0.5,1.0,exp2((clamp(dot(shading_view,-_12760),0.0,1.0)-1.0)*pixel.subsurfacePower))*_15227)*0.31830987);
vec3 _17370;
if (_20162>0.0)
{
vec3 _18545=normalize(shading_view+_12760);
vec3 _11884=cross(shading_normal,_18545);
float _12339=clamp(dot(shading_normal,_18545),0.0,1.0)*pixel.roughness;
float _12273=min(pixel.roughness/(dot(_11884,_11884)+(_12339*_12339)),453.5);
float _24230=pow(1.0-clamp(dot(_12760,_18545),0.0,1.0),5.0);
_17370=_6308+((mix(_6308,pixel.diffuseColor*0.31830987,vec3(1.0))+(((vec3(_24230)+(pixel.f0*(1.0-_24230)))*((_12273*(_12273*0.31830987))*(0.5/max(mix((2.0*_20162)*shading_NoV,_20162+shading_NoV,pixel.roughness),7.7e-06))))*pixel.energyCompensation))*(_20162*1.0));
}
else
{
_17370=_6308;
}
color += ((_17370*_24823.colorIntensity.xyz)*(_24823.colorIntensity.w*_24823.attenuation));
}
void evaluateExtraDirectionalLights(MaterialInputs material,PixelParams pixel,inout vec3 color)
{
highp int _17551=object_uniforms_flagsChannels & 255;
int mp_copy_17551=_17551;
if (_4)
{
return;
}
for (int _22331=0; _22331<frameUniforms.hzzz; _22331++)
{
highp int _7155=int(frameUniforms.fzzz[_22331].w);
int mp_copy_7155=_7155;
if ((mp_copy_7155 & mp_copy_17551)!=0)
{
Light _21403=Light(frameUniforms.gzzz[_22331],frameUniforms.fzzz[_22331].xyz,1.0,_5,clamp(dot(shading_normal,frameUniforms.fzzz[_22331].xyz),0.0,1.0),_5,_6,_7,_7,_14,_15,_7155);
float _16569=_21403.NoL;
vec3 _8838=_21403.l;
float _11305=1.0-pixel.thickness;
vec3 _8842=pixel.subsurfaceColor*((mix(((_16569*pixel.thickness)+_11305)*0.5,1.0,exp2((clamp(dot(shading_view,-_8838),0.0,1.0)-1.0)*pixel.subsurfacePower))*_11305)*0.31830987);
vec3 _19905;
if (_16569>0.0)
{
vec3 _21080=normalize(shading_view+_8838);
vec3 _14419=cross(shading_normal,_21080);
float _8417=clamp(dot(shading_normal,_21080),0.0,1.0)*pixel.roughness;
float _14808=min(pixel.roughness/(dot(_14419,_14419)+(_8417*_8417)),453.5);
float _20308=pow(1.0-clamp(dot(_8838,_21080),0.0,1.0),5.0);
_19905=_8842+((mix(_8842,pixel.diffuseColor*0.31830987,vec3(1.0))+(((vec3(_20308)+(pixel.f0*(1.0-_20308)))*((_14808*(_14808*0.31830987))*(0.5/max(mix((2.0*_16569)*shading_NoV,_16569+shading_NoV,pixel.roughness),7.7e-06))))*pixel.energyCompensation))*(_16569*1.0));
}
else
{
_19905=_8842;
}
color += ((_19905*_21403.colorIntensity.xyz)*(_21403.colorIntensity.w*_21403.attenuation));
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
object_uniforms_flagsChannels=objectUniforms.a[instance_index].flagsChannels;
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
highp vec2 _9810=NodeCtx(vertex_uv01,vec2(0.0),vec3(0.0),vec3(0.0,1.0,0.0),vec3(0.0),vec3(0.0,1.0,0.0),0.0).uv0;
highp float _14892=_9810.x;
vec4 _19221=texture(materialParams_tride_images_0,vec3(_14892,_9810.y,P.n0_layer));
vec3 _24138=_19221.xyz;
vec3 _11003=mix(_24138,vec3(1.0)-_24138,vec3(clamp(P.n0_invert,0.0,1.0)))*P.n0_power;
vec4 _8673=_19221;
_8673.x=_11003.x;
_8673.y=_11003.y;
_8673.z=_11003.z;
vec4 _19823=mix(_8673,_8673*vec4(P.n1_color,1.0),vec4(clamp(P.n2_mix,0.0,1.0)));
vec3 _20277=_19823.xyz;
vec3 _21101=_20277*P.n3_brightness;
vec3 _22170=mix(_21101,vec3(1.0)-_21101,vec3(clamp(P.n3_invert,0.0,1.0)));
float _24909=P.n3_hue;
highp float hp_copy_24909=_24909;
float _22327=P.n3_saturation;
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
float _13406=P.n4_rotation.z;
highp float hp_copy_13406=_13406;
highp float _8403=radians(hp_copy_13406);
highp float _12249=cos(_8403);
highp float _6434=sin(_8403);
vec2 _14192=P.n4_scale.xy;
highp vec2 hp_copy_14192=_14192;
highp float _17240=clamp(vec2((((mat2(vec2(_12249,-_6434),vec2(_6434,_12249))*((vec2(_14892,1.0-_9810.y)-vec2(0.5))-P.n4_translation.xy))/(max(abs(hp_copy_14192),vec2(1e-06))*((step(vec2(0.0),hp_copy_14192)*2.0)-vec2(1.0))))+vec2(0.5)).x,_38).x*P.n5_repetition,0.0,1.0);
float _23291=P.n5_gamma;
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
vec4 _18856=mix(vec4(mix(_20277,(((pow(max(mp_copy_11856,vec3(0.0)),vec3(1.0/max(P.n3_gamma,0.01)))-vec3(0.5))*(1.0+P.n3_contrast))+vec3(0.5))*(P.n3_gain*exp2(P.n3_exposure)),vec3(clamp(P.n3_mask,0.0,1.0))),_19823.w),vec4(mix(P.n6_c0,P.n6_c1,vec3(clamp((clamp(dot(vec4(vec3(mix(_10367,1.0-_10367,clamp(P.n5_invert,0.0,1.0))),1.0).xyz,vec3(0.2126,0.7152,0.0722)),0.0,1.0)-P.n6_p0)/max(P.n6_p1-P.n6_p0,1e-06),0.0,1.0))),1.0),vec4(clamp(P.n7_mix,0.0,1.0)));
vec3 _12578=max(_18856.xyz,vec3(0.0));
vec4 _13747=vec4(_12578,P.baseColorFactor.w*_18856.w);
float _21545=1.0-clamp(P.diffuseTransmission,0.0,1.0);
MaterialInputs _18064=MaterialInputs(vec4(_13747.xyz*_21545,_13747.w),P.roughnessFactor,P.metallicFactor,_18345.reflectance,_18345.ambientOcclusion,vec4((_12578*P.emissiveStrength)+(P.rimColor*pow(max(1.0-shading_NoV,0.0),max(P.rimPower,0.001))),0.0),_18345.iridescence,_18345.iridescenceIor,_18345.iridescenceThickness,_18345.clearCoat,_18345.clearCoatRoughness,_18345.anisotropy,_18345.anisotropyDirection,_21545,12.234,P.diffuseTransmissionColor);
MaterialInputs _11531=MaterialInputs(_18064.baseColor,_18064.roughness,_18064.metallic,_18064.reflectance,_18064.ambientOcclusion,_18064.emissive,_18064.iridescence,_18064.iridescenceIor,_18064.iridescenceThickness,_18064.clearCoat,_18064.clearCoatRoughness,_18064.anisotropy,_18064.anisotropyDirection,_18064.thickness,_18064.subsurfacePower,_18064.subsurfaceColor);
PixelParams _18065=PixelParams(_16,_21,_16,_21,_16,_16,_21,_16,_21);
float _22092=1.0-_11531.metallic;
PixelParams _7084=PixelParams(_11531.baseColor.xyz*_22092,_18065.perceptualRoughness,(_11531.baseColor.xyz*_11531.metallic)+vec3(((0.16*_11531.reflectance)*_11531.reflectance)*_22092),_18065.roughness,_18065.dfg,_18065.energyCompensation,_18065.thickness,_18065.subsurfaceColor,_18065.subsurfacePower);
float _16744=clamp(_11531.roughness,0.089,1.0);
PixelParams _15733=PixelParams(_7084.diffuseColor,_16744,_7084.f0,_16744*_16744,_7084.dfg,_7084.energyCompensation,_7084.thickness,_7084.subsurfaceColor,_7084.subsurfacePower);
PixelParams _14047=PixelParams(_15733.diffuseColor,_15733.perceptualRoughness,_15733.f0,_15733.roughness,_15733.dfg,_15733.energyCompensation,clamp(_11531.thickness,0.0,1.0),_11531.subsurfaceColor,_11531.subsurfacePower);
highp float _24662=_14047.perceptualRoughness;
highp vec3 _22266=_14047.f0;
vec3 mp_copy_22266=_22266;
vec3 _8360=textureLod(sampler0_iblDFG,vec2(shading_NoV,_24662),0.0).xyz;
PixelParams _20733=PixelParams(_14047.diffuseColor,_24662,_22266,_14047.roughness,_8360,vec3(1.0)+(mp_copy_22266*((1.0/_8360.y)-1.0)),_14047.thickness,_14047.subsurfaceColor,_14047.subsurfacePower);
highp vec3 _11705=vec3((vertex_position.xy*(0.5/vertex_position.w))+vec2(0.5),gl_FragCoord.z);
highp vec2 _7147=_11705.xy;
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
vec3 _17220=vec4(unpackHalf2x16(floatBitsToUint(lightsUniforms.a[_9331][2].x)),unpackHalf2x16(floatBitsToUint(lightsUniforms.a[_9331][2].y)).x,_38).xyz;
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
_12504=mix(_15803,_1061[clamp(mp_copy_16146,0u,16u)],vec3(0.8));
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
highp vec3 _23845=_11531.emissive.xyz*mix(1.0,frameUniforms.x,_11531.emissive.w);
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