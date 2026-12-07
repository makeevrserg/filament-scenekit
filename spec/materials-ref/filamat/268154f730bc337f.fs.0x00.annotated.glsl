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
float thickness;
float transmission;
float ior;
};
struct PixelParams
{
vec3 diffuseColor;
float perceptualRoughness;
float perceptualRoughnessUnclamped;
vec3 f0;
float roughness;
vec3 dfg;
vec3 energyCompensation;
float thickness;
float etaRI;
float etaIR;
float transmission;
float uThickness;
vec3 absorption;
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
struct Refraction
{
vec3 position;
vec3 direction;
float d;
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
const vec3 _971[17]=vec3[](vec3(0.0),vec3(0.0,0.0,0.1647),vec3(0.0,0.0,0.3647),vec3(0.0,0.0,0.6647),vec3(0.0,0.0,0.9647),vec3(0.0,0.9255,0.9255),vec3(0.0,0.5647,0.0),vec3(0.0,0.7843,0.0),vec3(1.0,1.0,0.0),vec3(0.90588,0.75294,0.0),vec3(1.0,0.5647,0.0),vec3(1.0,0.0,0.0),vec3(0.8392,0.0,0.0),vec3(1.0,0.0,1.0),vec3(0.6,0.3333,0.7882),vec3(1.0),vec3(1.0));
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
vec4 _34;
uvec3 _35;
float _36;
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
vec3 d;
float e;
float f;
float g;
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
uniform mediump sampler2DArray sampler0_ssr;
uniform mediump samplerCube sampler0_fog;
in vec4 vertex_color;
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
vec3 _20896;
if (CONFIG_STATIC_TEXTURE_TARGET_WORKAROUND)
{
_20896=textureLod(sampler0_iblSpecular,n,frameUniforms.lz).xyz;
}
else
{
_20896=_27;
}
if (frameUniforms.mz[0].x==65504.0)
{
if (CONFIG_STATIC_TEXTURE_TARGET_WORKAROUND)
{
return _20896;
}
else
{
return textureLod(sampler0_iblSpecular,n,frameUniforms.lz).xyz;
}
}
else
{
vec3 _12072;
if (_2)
{
_12072=frameUniforms.mz[0]+(((frameUniforms.mz[1]*n.y)+(frameUniforms.mz[2]*n.z))+(frameUniforms.mz[3]*n.x));
}
else
{
_12072=frameUniforms.mz[0];
}
vec3 _17308;
if (_3)
{
_17308=_12072+(((((frameUniforms.mz[4]*(n.y*n.x))+(frameUniforms.mz[5]*(n.y*n.z)))+(frameUniforms.mz[6]*(((3.0*n.z)*n.z)-1.0)))+(frameUniforms.mz[7]*(n.z*n.x)))+(frameUniforms.mz[8]*((n.x*n.x)-(n.y*n.y))));
}
else
{
_17308=_12072;
}
return max(_17308,vec3(0.0));
}
}
void evaluateDirectionalLight(MaterialInputs material,PixelParams pixel,inout vec3 color)
{
Light _20132=Light(frameUniforms.pz,frameUniforms.nz,1.0,_33,clamp(dot(shading_normal,frameUniforms.nz),0.0,1.0),_33,_32,_31,_31,_30,_28,frameUniforms.ez & 255);
highp int _10762=_20132.channels;
int mp_copy_10762=_10762;
highp int _20570=object_uniforms_flagsChannels & 255;
int mp_copy_20570=_20570;
if ((mp_copy_10762 & mp_copy_20570)==0)
{
return;
}
if (_20132.NoL<=0.0)
{
return;
}
vec3 _13903=_20132.l;
vec3 _21875=normalize(shading_view+_13903);
float _9319=_20132.NoL;
vec3 _13271=cross(shading_normal,_21875);
float _13726=clamp(dot(shading_normal,_21875),0.0,1.0)*pixel.roughness;
float _13660=min(pixel.roughness/(dot(_13271,_13271)+(_13726*_13726)),453.5);
float _8933=pow(1.0-clamp(dot(_13903,_21875),0.0,1.0),5.0);
color += (((((pixel.diffuseColor*0.31830987)*(1.0-pixel.transmission))+(((vec3(_8933)+(pixel.f0*(1.0-_8933)))*((_13660*(_13660*0.31830987))*(0.5/max(mix((2.0*_9319)*shading_NoV,_9319+shading_NoV,pixel.roughness),7.7e-06))))*pixel.energyCompensation))*_20132.colorIntensity.xyz)*(((_20132.colorIntensity.w*_20132.attenuation)*_9319)*1.0));
}
void evaluateExtraDirectionalLights(MaterialInputs material,PixelParams pixel,inout vec3 color)
{
highp int _18938=object_uniforms_flagsChannels & 255;
int mp_copy_18938=_18938;
if (_4)
{
return;
}
for (int _17261=0; _17261<frameUniforms.hzzz; _17261++)
{
float _8757=clamp(dot(shading_normal,frameUniforms.fzzz[_17261].xyz),0.0,1.0);
highp int _8542=int(frameUniforms.fzzz[_17261].w);
int mp_copy_8542=_8542;
if ((mp_copy_8542 & mp_copy_18938)!=0)
{
if (_8757>0.0)
{
Light _7558=Light(frameUniforms.gzzz[_17261],frameUniforms.fzzz[_17261].xyz,1.0,_5,_8757,_5,_6,_7,_7,_10,_14,_8542);
vec3 _9786=_7558.l;
vec3 _17953=normalize(shading_view+_9786);
float _24468=_7558.NoL;
vec3 _15806=cross(shading_normal,_17953);
float _9804=clamp(dot(shading_normal,_17953),0.0,1.0)*pixel.roughness;
float _16195=min(pixel.roughness/(dot(_15806,_15806)+(_9804*_9804)),453.5);
float _11469=pow(1.0-clamp(dot(_9786,_17953),0.0,1.0),5.0);
color += (((((pixel.diffuseColor*0.31830987)*(1.0-pixel.transmission))+(((vec3(_11469)+(pixel.f0*(1.0-_11469)))*((_16195*(_16195*0.31830987))*(0.5/max(mix((2.0*_24468)*shading_NoV,_24468+shading_NoV,pixel.roughness),7.7e-06))))*pixel.energyCompensation))*_7558.colorIntensity.xyz)*(((_7558.colorIntensity.w*_7558.attenuation)*_24468)*1.0));
}
}
}
}
vec4 fog(highp vec3 view,mediump samplerCube fogColorTexture)
{
highp float _10777=length(view);
if (_10777<frameUniforms.gzz)
{
return vec4(0.0);
}
if (_10777>frameUniforms.kzz)
{
return vec4(0.0);
}
highp float _10146=frameUniforms.jzz*view.y;
highp float _10261;
if (abs(_10146)>0.00125)
{
_10261=(frameUniforms.fzz.z-(frameUniforms.fzz.x*exp(frameUniforms.fzz.y-_10146)))/_10146;
}
else
{
_10261=frameUniforms.fzz.z;
}
highp float _11021=exp(-(_10261*max(_10777-frameUniforms.gzz,0.0)));
float mp_copy_11021=_11021;
float _7516=min(1.0-mp_copy_11021,frameUniforms.hzz);
vec3 _22570;
if (frameUniforms.mzz>0.0)
{
highp float _9001=(_10777*frameUniforms.pzz)-frameUniforms.qzz;
float mp_copy_9001=_9001;
highp vec2 _11103=unpackHalf2x16(frameUniforms.izz);
_22570=frameUniforms.lzz*textureLod(fogColorTexture,transpose(mat3(frameUniforms.i[0].xyz,frameUniforms.i[1].xyz,frameUniforms.i[2].xyz))*view,mix(_11103.y,_11103.x,clamp(mp_copy_9001,0.0,1.0))).xyz;
}
else
{
_22570=frameUniforms.lzz;
}
vec3 _23264=_22570*(frameUniforms.kz*_7516);
vec3 _20182;
if (frameUniforms.ozz>0.0)
{
highp float _22363=exp(-(_10261*max(_10777-frameUniforms.nzz,0.0)));
float mp_copy_22363=_22363;
highp float _24555=max(dot(normalize(view),frameUniforms.nz),0.0);
float mp_copy_24555=_24555;
_20182=_23264+((frameUniforms.pz.xyz*frameUniforms.pz.w)*(pow(mp_copy_24555,frameUniforms.ozz)*(1.0-mp_copy_22363)));
}
else
{
_20182=_23264;
}
return vec4(_20182,_7516);
}
void main()
{
object_uniforms_flagsChannels=objectUniforms.a[instance_index].flagsChannels;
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
MaterialInputs _18345=MaterialInputs(vec4(1.0),1.0,0.0,0.5,1.0,vec4(0.0,0.0,0.0,1.0),_15,_16,_16,_16,_16,_16,_16,_16,_15,0.5,1.0,1.5);
shading_normal=normalize(hp_copy_20039);
float _6437=dot(shading_normal,shading_view);
shading_NoV=max(_6437,0.0001);
vec4 _24244=P.baseColorFactor*vertex_color;
vec3 _18825=_24244.xyz*_24244.w;
vec4 _8673=_24244;
_8673.x=_18825.x;
_8673.y=_18825.y;
_8673.z=_18825.z;
MaterialInputs _18064=MaterialInputs(_8673,P.roughnessFactor,P.metallicFactor,_18345.reflectance,_18345.ambientOcclusion,vec4(P.emissiveFactor*P.emissiveStrength,0.0),_18345.sheenColor,_18345.sheenRoughness,_18345.iridescence,_18345.iridescenceIor,_18345.iridescenceThickness,_18345.clearCoat,_18345.clearCoatRoughness,_18345.anisotropy,_18345.anisotropyDirection,_18345.thickness,P.transmissionFactor,P.ior);
MaterialInputs _11531=MaterialInputs(_18064.baseColor,_18064.roughness,_18064.metallic,_18064.reflectance,_18064.ambientOcclusion,_18064.emissive,_18064.sheenColor,_18064.sheenRoughness,_18064.iridescence,_18064.iridescenceIor,_18064.iridescenceThickness,_18064.clearCoat,_18064.clearCoatRoughness,_18064.anisotropy,_18064.anisotropyDirection,_18064.thickness,_18064.transmission,_18064.ior);
PixelParams _18065=PixelParams(_15,_16,_16,_15,_16,_15,_15,_16,_16,_16,_16,_16,_15);
vec4 _20964=_11531.baseColor;
vec3 _8908=_20964.xyz/vec3(max(_20964.w,6.1035156e-05));
vec4 _22905;
_22905.x=_8908.x;
_22905.y=_8908.y;
_22905.z=_8908.z;
float _23282=_11531.metallic;
float _22092=1.0-_23282;
float _11856=max(1.0,_11531.ior);
float _22832=(_11856-1.0)/(_11856+1.0);
PixelParams _14047=PixelParams(_22905.xyz*_22092,_18065.perceptualRoughness,_18065.perceptualRoughnessUnclamped,(_22905.xyz*_23282)+vec3((_22832*_22832)*_22092),_18065.roughness,_18065.dfg,_18065.energyCompensation,_18065.thickness,_18065.etaRI,1.0/_11856,clamp(_11531.transmission,0.0,1.0),0.0,vec3(0.0));
float _13690=_11531.roughness;
float _16744=clamp(_13690,0.089,1.0);
PixelParams _15733=PixelParams(_14047.diffuseColor,_16744,_13690,_14047.f0,_16744*_16744,_14047.dfg,_14047.energyCompensation,_14047.thickness,_14047.etaRI,_14047.etaIR,_14047.transmission,_14047.uThickness,_14047.absorption);
highp vec3 _22270=_15733.f0;
vec3 mp_copy_22270=_22270;
vec3 _8360=textureLod(sampler0_iblDFG,vec2(shading_NoV,_15733.perceptualRoughness),0.0).xyz;
PixelParams _18307=PixelParams(_15733.diffuseColor,_15733.perceptualRoughness,_15733.perceptualRoughnessUnclamped,_22270,_15733.roughness,_8360,vec3(1.0)+(mp_copy_22270*((1.0/_8360.y)-1.0)),_15733.thickness,_15733.etaRI,_15733.etaIR,_15733.transmission,_15733.uThickness,_15733.absorption);
vec3 _16605=_18307.dfg;
vec3 _12618=_18307.f0;
vec3 _9312=mix(_16605.xxx,_16605.yyy,_12618);
float _9667=_18307.roughness;
float _22962=_18307.perceptualRoughness;
vec3 _23006=_18307.energyCompensation;
vec3 _17549=_18307.diffuseColor;
highp vec3 _17072=Refraction(vertex_worldPosition.xyz,-shading_view,0.0).position;
highp vec4 _16926=(frameUniforms.f[0][0]*_17072.x)+((frameUniforms.f[0][1]*_17072.y)+((frameUniforms.f[0][2]*_17072.z)+frameUniforms.f[0][3]));
float _13486=_18307.transmission;
float _19417=_9312.y;
float _21927=1.0-_13486;
vec3 _22758=(vec3(0.0)+(((((_9312*textureLod(sampler0_iblSpecular,mix((shading_normal*(2.0*_6437))-shading_view,shading_normal,vec3(_9667*_9667)),(frameUniforms.lz*_22962)*(2.0-_22962)).xyz)*_23006)*1.0)*frameUniforms.kz)+((((_17549*diffuseIrradiance(shading_normal))*((vec3(1.0)-_9312)*min(_11531.ambientOcclusion,1.0)))*frameUniforms.kz)*_21927)))+(((textureLod(sampler0_ssr,vec3((_16926.xy*(0.5/_16926.w))+vec2(0.5),0.0),max(0.0,((2.0*log2(mix(_18307.perceptualRoughnessUnclamped,0.0,clamp((_18307.etaIR*3.0)-2.0,0.0,1.0))))+frameUniforms.s)*0.8614)).xyz*(vec3(1.0)-(_9312*(1.0+((_13486*(1.0-_19417))/(1.0+_19417))))))*_17549)*_13486);
vec3 _12885;
if (RUNTIME_CONFIG_HAS_DIRECTIONAL_LIGHTING)
{
vec3 _16409=_22758;
evaluateDirectionalLight(_11531,_18307,_16409);
vec3 _16446=_16409;
evaluateExtraDirectionalLights(_11531,_18307,_16446);
_12885=_16446;
}
else
{
_12885=_22758;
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
vec3 _17220=vec4(unpackHalf2x16(floatBitsToUint(lightsUniforms.a[_9331][2].x)),unpackHalf2x16(floatBitsToUint(lightsUniforms.a[_9331][2].y)).x,_36).xyz;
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
_14382=_15803+(((((_17549*0.31830987)*_21927)+(((vec3(_9459)+(_12618*(1.0-_9459)))*((_14186*(_14186*0.31830987))*(0.5/max(mix((2.0*_9845)*shading_NoV,_9845+shading_NoV,_9667),7.7e-06))))*_23006))*_8489.colorIntensity.xyz)*(((_8489.colorIntensity.w*_8489.attenuation)*_9845)*1.0));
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
_12502=mix(_15803,_971[clamp(mp_copy_16146,0u,16u)],vec3(0.8));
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
float _14462=_11531.baseColor.w;
vec4 _11357=vec4(_20480*_14462,_14462);
vec4 _7974=_11531.emissive;
highp vec3 _10647=_7974.xyz*(mix(1.0,frameUniforms.x,_7974.w)*_11357.w);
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