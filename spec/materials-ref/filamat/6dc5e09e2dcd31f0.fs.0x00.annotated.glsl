#version 300 es
precision mediump float;
precision mediump int;
struct MaterialInputs
{
vec4 baseColor;
vec4 emissive;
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
#ifndef SPIRV_CROSS_CONSTANT_ID_19
#define SPIRV_CROSS_CONSTANT_ID_19 false
#endif
const bool RUNTIME_CONFIG_HAS_FOG=SPIRV_CROSS_CONSTANT_ID_19;
vec3 _2;
float _3;
vec3 _4;
float _5;
vec4 _6;
float _7;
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
vec3 c;
vec3 d;
vec3 e;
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
float p;
float q;
float r;
float s;
float t;
float u;
float v;
float w;
float x;
vec3 y;
float z;
vec3 az;
vec3 bz;
float cz;
highp uint dz;
} materialParams;
uniform mediump sampler2DArray materialParams_tride_images_0;
uniform mediump samplerCube sampler0_fog;
in vec4 vertex_color;
in highp vec2 vertex_uv01;
in highp vec4 vertex_worldPosition;
layout(location=0) out vec4 fragColor;
vec4 fog(highp vec3 view,mediump samplerCube fogColorTexture)
{
highp float _10490=length(view);
if (_10490<frameUniforms.gzz)
{
return vec4(0.0);
}
if (_10490>frameUniforms.kzz)
{
return vec4(0.0);
}
highp float _9858=frameUniforms.jzz*view.y;
highp float _9974;
if (abs(_9858)>0.00125)
{
_9974=(frameUniforms.fzz.z-(frameUniforms.fzz.x*exp(frameUniforms.fzz.y-_9858)))/_9858;
}
else
{
_9974=frameUniforms.fzz.z;
}
highp float _10734=exp(-(_9974*max(_10490-frameUniforms.gzz,0.0)));
float mp_copy_10734=_10734;
float _7229=min(1.0-mp_copy_10734,frameUniforms.hzz);
vec3 _22283;
if (frameUniforms.mzz>0.0)
{
highp float _8714=(_10490*frameUniforms.pzz)-frameUniforms.qzz;
float mp_copy_8714=_8714;
highp vec2 _10816=unpackHalf2x16(frameUniforms.izz);
_22283=frameUniforms.lzz*textureLod(fogColorTexture,transpose(mat3(frameUniforms.i[0].xyz,frameUniforms.i[1].xyz,frameUniforms.i[2].xyz))*view,mix(_10816.y,_10816.x,clamp(mp_copy_8714,0.0,1.0))).xyz;
}
else
{
_22283=frameUniforms.lzz;
}
vec3 _22977=_22283*(frameUniforms.kz*_7229);
vec3 _19895;
if (frameUniforms.ozz>0.0)
{
highp float _22076=exp(-(_9974*max(_10490-frameUniforms.nzz,0.0)));
float mp_copy_22076=_22076;
highp float _24268=max(dot(normalize(view),frameUniforms.nz),0.0);
float mp_copy_24268=_24268;
_19895=_22977+((frameUniforms.pz.xyz*frameUniforms.pz.w)*(pow(mp_copy_24268,frameUniforms.ozz)*(1.0-mp_copy_22076)));
}
else
{
_19895=_22977;
}
return vec4(_19895,_7229);
}
void main()
{
highp vec2 _9042=NodeCtx(vertex_uv01,vec2(0.0),vec3(0.0),vec3(0.0,1.0,0.0),vec3(0.0),vec3(0.0,1.0,0.0),0.0).uv0;
float _13406=P.n0_rotation.z;
highp float hp_copy_13406=_13406;
highp float _8403=radians(hp_copy_13406);
highp float _12249=cos(_8403);
highp float _6434=sin(_8403);
vec2 _14192=P.n0_scale.xy;
highp vec2 hp_copy_14192=_14192;
highp vec2 _24220=((mat2(vec2(_12249,-_6434),vec2(_6434,_12249))*((vec2(_9042.x,1.0-_9042.y)-vec2(0.5))-P.n0_translation.xy))/(max(abs(hp_copy_14192),vec2(1e-06))*((step(vec2(0.0),hp_copy_14192)*2.0)-vec2(1.0))))+vec2(0.5);
vec3 _24138=texture(materialParams_tride_images_0,vec3(vec2(_24220.x,1.0-_24220.y),P.n1_layer)).xyz;
vec3 _11003=mix(_24138,vec3(1.0)-_24138,vec3(clamp(P.n1_invert,0.0,1.0)))*P.n1_power;
vec4 _8673;
_8673.x=_11003.x;
_8673.y=_11003.y;
_8673.z=_11003.z;
float _8351=clamp(dot(_8673.xyz,vec3(0.2126,0.7152,0.0722)),0.0,1.0);
vec3 _9573=vec4(mix(mix(P.n2_c0,P.n2_c1,vec3(clamp((_8351-P.n2_p0)/max(P.n2_p1-P.n2_p0,1e-06),0.0,1.0))),P.n2_c2,vec3(clamp((_8351-P.n2_p1)/max(P.n2_p2-P.n2_p1,1e-06),0.0,1.0))),1.0).xyz;
vec3 _21101=_9573*P.n3_brightness;
vec3 _22171=mix(_21101,vec3(1.0)-_21101,vec3(clamp(P.n3_invert,0.0,1.0)));
float _24909=P.n3_hue;
highp float hp_copy_24909=_24909;
float _22327=P.n3_saturation;
highp float hp_copy_22327=_22327;
float _8607=_22171.z;
highp float hp_copy_8607=_8607;
float _13052=_22171.y;
highp float hp_copy_13052=_13052;
highp vec4 _25188=mix(vec4(_22171.zy,-1.0,0.6666667),vec4(_22171.yz,0.0,-0.33333334),vec4(step(hp_copy_8607,hp_copy_13052)));
float _7443=_22171.x;
highp vec4 _24842=mix(vec4(_25188.xyw,_7443),vec4(_7443,_25188.yzx),vec4(step(_25188.x,_7443)));
highp float _23805=_24842.x-min(_24842.w,_24842.y);
highp vec3 _22948=vec3(abs(_24842.z+((_24842.w-_24842.y)/((6.0*_23805)+1e-10))),_23805/(_24842.x+1e-10),_24842.x);
_22948.x=fract(_22948.x+(0.5*hp_copy_24909));
_22948.y=_22948.y*max(hp_copy_22327,0.0);
highp vec3 _11856=mix(vec3(1.0),clamp(abs(mod(vec3(_22948.x*6.0)+vec3(0.0,4.0,2.0),vec3(6.0))-vec3(3.0))-vec3(1.0),vec3(0.0),vec3(1.0)),vec3(_22948.y))*_22948.z;
vec3 mp_copy_11856=_11856;
vec4 _6830=P.baseColorFactor*vertex_color;
_6830.w=_6830.w*clamp(dot(mix(vec4(P.n5_bg,1.0),vec4(mix(P.n4_c0,P.n4_c1,vec3(clamp((_8351-P.n4_p0)/max(P.n4_p1-P.n4_p0,1e-06),0.0,1.0))),1.0),vec4(clamp(P.n5_mix,0.0,1.0))).xyz,vec3(0.2126,0.7152,0.0722)),0.0,1.0);
MaterialInputs _18063=MaterialInputs(_6830,vec4(max(vec4(mix(_9573,(((pow(max(mp_copy_11856,vec3(0.0)),vec3(1.0/max(P.n3_gamma,0.01)))-vec3(0.5))*(1.0+P.n3_contrast))+vec3(0.5))*(P.n3_gain*exp2(P.n3_exposure)),vec3(clamp(P.n3_mask,0.0,1.0))),_7).xyz,vec3(0.0))*P.emissiveStrength,0.0),_3,_3,_3,_2,vec4(_6830.w),MaterialInputs(vec4(1.0),vec4(0.0,0.0,0.0,1.0),_5,_5,_5,_4,vec4(0.0),1.0).postLightingMixFactor);
MaterialInputs _11358=MaterialInputs(_18063.baseColor,_18063.emissive,_3,_3,_3,_2,_18063.postLightingColor,_18063.postLightingMixFactor);
vec4 _9566=_11358.baseColor;
vec4 _7974=_11358.emissive;
highp vec3 _24591=_9566.xyz+(_7974.xyz*mix(1.0,frameUniforms.x,_7974.w));
vec4 _20488=_9566;
_20488.x=_24591.x;
_20488.y=_24591.y;
_20488.z=_24591.z;
fragColor=_20488;
fragColor=mix(fragColor,fragColor*_11358.postLightingColor,vec4(_11358.postLightingMixFactor));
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