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
};
#ifndef SPIRV_CROSS_CONSTANT_ID_19
#define SPIRV_CROSS_CONSTANT_ID_19 false
#endif
const bool RUNTIME_CONFIG_HAS_FOG=SPIRV_CROSS_CONSTANT_ID_19;
float _2;
vec3 _3;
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
vec3 b;
float c;
} materialParams;
uniform mediump samplerCube sampler0_fog;
in vec4 vertex_color;
in highp vec4 vertex_worldPosition;
layout(location=0) out vec4 fragColor;
vec4 fog(highp vec3 view,mediump samplerCube fogColorTexture)
{
highp float _8242=length(view);
if (_8242<frameUniforms.gzz)
{
return vec4(0.0);
}
if (_8242>frameUniforms.kzz)
{
return vec4(0.0);
}
highp float _7610=frameUniforms.jzz*view.y;
highp float _7726;
if (abs(_7610)>0.00125)
{
_7726=(frameUniforms.fzz.z-(frameUniforms.fzz.x*exp(frameUniforms.fzz.y-_7610)))/_7610;
}
else
{
_7726=frameUniforms.fzz.z;
}
highp float _8486=exp(-(_7726*max(_8242-frameUniforms.gzz,0.0)));
float mp_copy_8486=_8486;
float _24052=min(1.0-mp_copy_8486,frameUniforms.hzz);
vec3 _20035;
if (frameUniforms.mzz>0.0)
{
highp float _6466=(_8242*frameUniforms.pzz)-frameUniforms.qzz;
float mp_copy_6466=_6466;
highp vec2 _8568=unpackHalf2x16(frameUniforms.izz);
_20035=frameUniforms.lzz*textureLod(fogColorTexture,transpose(mat3(frameUniforms.i[0].xyz,frameUniforms.i[1].xyz,frameUniforms.i[2].xyz))*view,mix(_8568.y,_8568.x,clamp(mp_copy_6466,0.0,1.0))).xyz;
}
else
{
_20035=frameUniforms.lzz;
}
vec3 _8115=_20035*(frameUniforms.kz*_24052);
vec3 _17647;
if (frameUniforms.ozz>0.0)
{
highp float _19828=exp(-(_7726*max(_8242-frameUniforms.nzz,0.0)));
float mp_copy_19828=_19828;
highp float _22020=max(dot(normalize(view),frameUniforms.nz),0.0);
float mp_copy_22020=_22020;
_17647=_8115+((frameUniforms.pz.xyz*frameUniforms.pz.w)*(pow(mp_copy_22020,frameUniforms.ozz)*(1.0-mp_copy_19828)));
}
else
{
_17647=_8115;
}
return vec4(_17647,_24052);
}
void main()
{
MaterialInputs _18063=MaterialInputs(P.baseColorFactor*vertex_color,vec4(P.emissiveFactor*P.emissiveStrength,0.0),_2,_2,_2,_3);
MaterialInputs _11357=MaterialInputs(_18063.baseColor,_18063.emissive,_2,_2,_2,_3);
vec4 _9566=_11357.baseColor;
vec4 _7974=_11357.emissive;
highp vec3 _24591=_9566.xyz+(_7974.xyz*mix(1.0,frameUniforms.x,_7974.w));
vec4 _20488=_9566;
_20488.x=_24591.x;
_20488.y=_24591.y;
_20488.z=_24591.z;
fragColor=_20488;
if (RUNTIME_CONFIG_HAS_FOG)
{
highp vec3 param=frameUniforms.rzz*(vertex_worldPosition.xyz-frameUniforms.b[3].xyz);
vec4 _17799=fog(param,sampler0_fog);
vec4 _15740=fragColor;
vec3 _8269=(_15740.xyz*(1.0-_17799.w))+_17799.xyz;
fragColor.x=_8269.x;
fragColor.y=_8269.y;
fragColor.z=_8269.z;
}
}