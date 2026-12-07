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
float _4;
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
highp float c;
highp float d;
highp float e;
highp float f;
highp float g;
highp float h;
highp float i;
highp float j;
highp float k;
highp float l;
vec3 m;
vec3 n;
vec3 o;
highp float p;
highp float q;
highp float r;
highp float s;
highp float t;
highp float u;
highp float v;
highp float w;
highp float x;
highp float y;
vec3 z;
vec3 az;
vec3 bz;
highp float cz;
highp float dz;
highp float ez;
highp float fz;
highp float gz;
highp float hz;
highp float iz;
highp float jz;
highp float kz;
highp float lz;
float mz;
vec3 nz;
vec3 oz;
vec3 pz;
highp float qz;
highp float rz;
highp float sz;
highp float tz;
highp float uz;
highp float vz;
highp float wz;
highp float xz;
highp float yz;
highp float zz;
float azz;
float bzz;
float czz;
float dzz;
float ezz;
vec3 fzz;
float gzz;
float hzz;
float izz;
float jzz;
float kzz;
float lzz;
vec3 mzz;
vec3 nzz;
vec3 ozz;
float pzz;
float qzz;
float rzz;
float szz;
float tzz;
vec3 uzz;
float vzz;
vec3 wzz;
vec3 xzz;
vec3 yzz;
vec3 zzz;
vec3 azzz;
highp uint bzzz;
} materialParams;
uniform mediump samplerCube sampler0_fog;
in vec4 vertex_color;
in highp vec2 vertex_uv01;
in highp vec4 vertex_worldPosition;
in highp vec4 variable_trideObject;
in highp vec4 variable_trideNormal;
layout(location=0) out vec4 fragColor;
vec4 fog(highp vec3 view,mediump samplerCube fogColorTexture)
{
highp float _8529=length(view);
if (_8529<frameUniforms.gzz)
{
return vec4(0.0);
}
if (_8529>frameUniforms.kzz)
{
return vec4(0.0);
}
highp float _7897=frameUniforms.jzz*view.y;
highp float _8013;
if (abs(_7897)>0.00125)
{
_8013=(frameUniforms.fzz.z-(frameUniforms.fzz.x*exp(frameUniforms.fzz.y-_7897)))/_7897;
}
else
{
_8013=frameUniforms.fzz.z;
}
highp float _8773=exp(-(_8013*max(_8529-frameUniforms.gzz,0.0)));
float mp_copy_8773=_8773;
float _24368=min(1.0-mp_copy_8773,frameUniforms.hzz);
vec3 _20353;
if (frameUniforms.mzz>0.0)
{
highp float _6753=(_8529*frameUniforms.pzz)-frameUniforms.qzz;
float mp_copy_6753=_6753;
highp vec2 _8855=unpackHalf2x16(frameUniforms.izz);
_20353=frameUniforms.lzz*textureLod(fogColorTexture,transpose(mat3(frameUniforms.i[0].xyz,frameUniforms.i[1].xyz,frameUniforms.i[2].xyz))*view,mix(_8855.y,_8855.x,clamp(mp_copy_6753,0.0,1.0))).xyz;
}
else
{
_20353=frameUniforms.lzz;
}
vec3 _8402=_20353*(frameUniforms.kz*_24368);
vec3 _17934;
if (frameUniforms.ozz>0.0)
{
highp float _20118=exp(-(_8013*max(_8529-frameUniforms.nzz,0.0)));
float mp_copy_20118=_20118;
highp float _22307=max(dot(normalize(view),frameUniforms.nz),0.0);
float mp_copy_22307=_22307;
_17934=_8402+((frameUniforms.pz.xyz*frameUniforms.pz.w)*(pow(mp_copy_22307,frameUniforms.ozz)*(1.0-mp_copy_20118)));
}
else
{
_17934=_8402;
}
return vec4(_17934,_24368);
}
void main()
{
NodeCtx _13196=NodeCtx(vertex_uv01,vec2(0.0),variable_trideObject.xyz,normalize(variable_trideNormal.xyz),vec3(0.0),vec3(0.0,1.0,0.0),0.0);
highp vec3 _15083=_13196.pos;
highp float _19333=fract(P.n0_phase);
highp uint _22563=uint(int(floor(P.n0_seed)));
highp uint _9858=uint(clamp(floor(P.n0_loopCells+0.5),1.0,65536.0));
highp int _20736=int(clamp(floor(P.n0_octaves+0.5),1.0,16.0));
highp float _20823=clamp(P.n0_omega,0.0,1.0);
highp float _11615=clamp(P.n0_lacunarity,1.0,8.0);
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
highp vec3 _24507=_15083*_15822;
highp float _13999=_19333*float(_18115);
highp vec3 _23077=floor(_24507);
highp vec3 _21401=_24507-_23077;
highp uvec3 _19221=uvec3(ivec3(_23077));
highp float _17529=floor(_13999);
highp float _17791=_13999-_17529;
highp uint _14532=uint(_17529) % _18115;
highp uint _9386=(_14532+1u) % _18115;
highp uint _17076=((_17203 >> 22u) ^ _17203)+_19221.x;
highp uint _13950=(_17076*747796405u)+2891336453u;
highp uint _17204=((_13950 >> ((_13950 >> 28u)+4u)) ^ _13950)*277803737u;
highp uint _13951=((_17076+1u)*747796405u)+2891336453u;
highp uint _17205=((_13951 >> ((_13951 >> 28u)+4u)) ^ _13951)*277803737u;
highp uint _13033=_19221.y;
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
highp uint _17495=_19221.z;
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
highp float _19669;
if ((_7645 & 1u)==0u)
{
_19669=_21381;
}
else
{
_19669=-_21381;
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
highp float _7607=(_19669+_13259)+_11017;
highp uint _18261=_21226.y;
highp uint _13965=((_18261+_14532)*747796405u)+2891336453u;
highp uint _17219=((_13965 >> ((_13965 >> 28u)+4u)) ^ _13965)*277803737u;
highp float _24977=_15510-1.0;
highp uint _22597=((_17219 >> 22u) ^ _17219) >> 27u;
highp float _21382=(_22597<24u) ? _24977 : _12963;
highp float _17362=(_22597<16u) ? _12963 : _12964;
highp float _13402=(_22597<8u) ? _12964 : _17791;
highp float _19670;
if ((_22597 & 1u)==0u)
{
_19670=_21382;
}
else
{
_19670=-_21382;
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
highp float _17761=_10986.x;
highp float _24247=_7607+(_17761*(((_19670+_13260)+_11018)-_7607));
highp uint _24488=_21226.z;
highp uint _13966=((_24488+_14532)*747796405u)+2891336453u;
highp uint _17220=((_13966 >> ((_13966 >> 28u)+4u)) ^ _13966)*277803737u;
highp float _24978=_12963-1.0;
highp uint _22598=((_17220 >> 22u) ^ _17220) >> 27u;
highp float _21383=(_22598<24u) ? _15510 : _24978;
highp float _17363=(_22598<16u) ? _24978 : _12964;
highp float _13403=(_22598<8u) ? _12964 : _17791;
highp float _19671;
if ((_22598 & 1u)==0u)
{
_19671=_21383;
}
else
{
_19671=-_21383;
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
highp float _7608=(_19671+_13261)+_11019;
highp uint _18262=_21226.w;
highp uint _13967=((_18262+_14532)*747796405u)+2891336453u;
highp uint _17221=((_13967 >> ((_13967 >> 28u)+4u)) ^ _13967)*277803737u;
highp uint _7646=((_17221 >> 22u) ^ _17221) >> 27u;
highp float _21384=(_7646<24u) ? _24977 : _24978;
highp float _17364=(_7646<16u) ? _24978 : _12964;
highp float _13404=(_7646<8u) ? _12964 : _17791;
highp float _19672;
if ((_7646 & 1u)==0u)
{
_19672=_21384;
}
else
{
_19672=-_21384;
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
highp uint _17222=((_13968 >> ((_13968 >> 28u)+4u)) ^ _13968)*277803737u;
highp float _24979=_12964-1.0;
highp uint _22599=((_17222 >> 22u) ^ _17222) >> 27u;
highp float _21385=(_22599<24u) ? _15510 : _12963;
highp float _17365=(_22599<16u) ? _12963 : _24979;
highp float _13405=(_22599<8u) ? _24979 : _17791;
highp float _19673;
if ((_22599 & 1u)==0u)
{
_19673=_21385;
}
else
{
_19673=-_21385;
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
highp float _7609=(_19673+_13263)+_11020;
highp uint _18263=_10305.y;
highp uint _13969=((_18263+_14532)*747796405u)+2891336453u;
highp uint _17223=((_13969 >> ((_13969 >> 28u)+4u)) ^ _13969)*277803737u;
highp uint _7647=((_17223 >> 22u) ^ _17223) >> 27u;
highp float _21386=(_7647<24u) ? _24977 : _12963;
highp float _17366=(_7647<16u) ? _12963 : _24979;
highp float _13406=(_7647<8u) ? _24979 : _17791;
highp float _19674;
if ((_7647 & 1u)==0u)
{
_19674=_21386;
}
else
{
_19674=-_21386;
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
highp float _11968;
if ((_7647 & 4u)==0u)
{
_11968=_13406;
}
else
{
_11968=-_13406;
}
highp float _24249=_7609+(_17761*(((_19674+_13264)+_11968)-_7609));
highp uint _24490=_10305.z;
highp uint _13970=((_24490+_14532)*747796405u)+2891336453u;
highp uint _17224=((_13970 >> ((_13970 >> 28u)+4u)) ^ _13970)*277803737u;
highp uint _7648=((_17224 >> 22u) ^ _17224) >> 27u;
highp float _21387=(_7648<24u) ? _15510 : _24978;
highp float _17367=(_7648<16u) ? _24978 : _24979;
highp float _13407=(_7648<8u) ? _24979 : _17791;
highp float _19675;
if ((_7648 & 1u)==0u)
{
_19675=_21387;
}
else
{
_19675=-_21387;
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
highp float _7610=(_19675+_13265)+_11021;
highp uint _18264=_10305.w;
highp uint _13971=((_18264+_14532)*747796405u)+2891336453u;
highp uint _17225=((_13971 >> ((_13971 >> 28u)+4u)) ^ _13971)*277803737u;
highp uint _7649=((_17225 >> 22u) ^ _17225) >> 27u;
highp float _21388=(_7649<24u) ? _24977 : _24978;
highp float _17368=(_7649<16u) ? _24978 : _24979;
highp float _13408=(_7649<8u) ? _24979 : _17791;
highp float _19676;
if ((_7649 & 1u)==0u)
{
_19676=_21388;
}
else
{
_19676=-_21388;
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
highp float _11969;
if ((_7649 & 4u)==0u)
{
_11969=_13408;
}
else
{
_11969=-_13408;
}
highp float _24001=_10986.y;
highp float _15692=_24247+(_24001*((_7608+(_17761*(((_19672+_13262)+_11967)-_7608)))-_24247));
highp float _24002=_10986.z;
highp float _15597=_15692+(_24002*((_24249+(_24001*((_7610+(_17761*(((_19676+_13266)+_11969)-_7610)))-_24249)))-_15692));
highp float _8872=_17791-1.0;
highp uint _13972=((_24975+_9386)*747796405u)+2891336453u;
highp uint _17226=((_13972 >> ((_13972 >> 28u)+4u)) ^ _13972)*277803737u;
highp uint _7650=((_17226 >> 22u) ^ _17226) >> 27u;
highp float _21389=(_7650<24u) ? _15510 : _12963;
highp float _17369=(_7650<16u) ? _12963 : _12964;
highp float _13409=(_7650<8u) ? _12964 : _8872;
highp float _19677;
if ((_7650 & 1u)==0u)
{
_19677=_21389;
}
else
{
_19677=-_21389;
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
highp float _18623=(_19677+_13267)+_11910;
highp uint _13973=((_18261+_9386)*747796405u)+2891336453u;
highp uint _17227=((_13973 >> ((_13973 >> 28u)+4u)) ^ _13973)*277803737u;
highp uint _7651=((_17227 >> 22u) ^ _17227) >> 27u;
highp float _21390=(_7651<24u) ? _24977 : _12963;
highp float _17370=(_7651<16u) ? _12963 : _12964;
highp float _13410=(_7651<8u) ? _12964 : _8872;
highp float _19678;
if ((_7651 & 1u)==0u)
{
_19678=_21390;
}
else
{
_19678=-_21390;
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
highp float _11970;
if ((_7651 & 4u)==0u)
{
_11970=_13410;
}
else
{
_11970=-_13410;
}
highp float _16192=_18623+(_17761*(((_19678+_13268)+_11970)-_18623));
highp uint _13974=((_24488+_9386)*747796405u)+2891336453u;
highp uint _17228=((_13974 >> ((_13974 >> 28u)+4u)) ^ _13974)*277803737u;
highp uint _7652=((_17228 >> 22u) ^ _17228) >> 27u;
highp float _21391=(_7652<24u) ? _15510 : _24978;
highp float _17371=(_7652<16u) ? _24978 : _12964;
highp float _13411=(_7652<8u) ? _12964 : _8872;
highp float _19679;
if ((_7652 & 1u)==0u)
{
_19679=_21391;
}
else
{
_19679=-_21391;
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
highp float _18624=(_19679+_13269)+_11911;
highp uint _13975=((_18262+_9386)*747796405u)+2891336453u;
highp uint _17229=((_13975 >> ((_13975 >> 28u)+4u)) ^ _13975)*277803737u;
highp uint _7653=((_17229 >> 22u) ^ _17229) >> 27u;
highp float _21392=(_7653<24u) ? _24977 : _24978;
highp float _17372=(_7653<16u) ? _24978 : _12964;
highp float _13412=(_7653<8u) ? _12964 : _8872;
highp float _19680;
if ((_7653 & 1u)==0u)
{
_19680=_21392;
}
else
{
_19680=-_21392;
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
highp float _11971;
if ((_7653 & 4u)==0u)
{
_11971=_13412;
}
else
{
_11971=-_13412;
}
highp uint _13976=((_24489+_9386)*747796405u)+2891336453u;
highp uint _17230=((_13976 >> ((_13976 >> 28u)+4u)) ^ _13976)*277803737u;
highp uint _7654=((_17230 >> 22u) ^ _17230) >> 27u;
highp float _21393=(_7654<24u) ? _15510 : _12963;
highp float _17373=(_7654<16u) ? _12963 : _24979;
highp float _13413=(_7654<8u) ? _24979 : _8872;
highp float _19681;
if ((_7654 & 1u)==0u)
{
_19681=_21393;
}
else
{
_19681=-_21393;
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
highp float _18625=(_19681+_13271)+_11912;
highp uint _13977=((_18263+_9386)*747796405u)+2891336453u;
highp uint _17231=((_13977 >> ((_13977 >> 28u)+4u)) ^ _13977)*277803737u;
highp uint _7655=((_17231 >> 22u) ^ _17231) >> 27u;
highp float _21394=(_7655<24u) ? _24977 : _12963;
highp float _17374=(_7655<16u) ? _12963 : _24979;
highp float _13414=(_7655<8u) ? _24979 : _8872;
highp float _19682;
if ((_7655 & 1u)==0u)
{
_19682=_21394;
}
else
{
_19682=-_21394;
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
highp float _11972;
if ((_7655 & 4u)==0u)
{
_11972=_13414;
}
else
{
_11972=-_13414;
}
highp float _16194=_18625+(_17761*(((_19682+_13272)+_11972)-_18625));
highp uint _13978=((_24490+_9386)*747796405u)+2891336453u;
highp uint _17232=((_13978 >> ((_13978 >> 28u)+4u)) ^ _13978)*277803737u;
highp uint _7656=((_17232 >> 22u) ^ _17232) >> 27u;
highp float _21395=(_7656<24u) ? _15510 : _24978;
highp float _17375=(_7656<16u) ? _24978 : _24979;
highp float _13415=(_7656<8u) ? _24979 : _8872;
highp float _19683;
if ((_7656 & 1u)==0u)
{
_19683=_21395;
}
else
{
_19683=-_21395;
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
highp float _11913;
if ((_7656 & 4u)==0u)
{
_11913=_13415;
}
else
{
_11913=-_13415;
}
highp float _18626=(_19683+_13273)+_11913;
highp uint _13979=((_18264+_9386)*747796405u)+2891336453u;
highp uint _17233=((_13979 >> ((_13979 >> 28u)+4u)) ^ _13979)*277803737u;
highp uint _7657=((_17233 >> 22u) ^ _17233) >> 27u;
highp float _21396=(_7657<24u) ? _24977 : _24978;
highp float _17376=(_7657<16u) ? _24978 : _24979;
highp float _13416=(_7657<8u) ? _24979 : _8872;
highp float _19684;
if ((_7657 & 1u)==0u)
{
_19684=_21396;
}
else
{
_19684=-_21396;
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
highp float _11973;
if ((_7657 & 4u)==0u)
{
_11973=_13416;
}
else
{
_11973=-_13416;
}
highp float _15694=_16192+(_24001*((_18624+(_17761*(((_19680+_13270)+_11971)-_18624)))-_16192));
_20114=_16305+(_17114*(_15597+((((_17791*_17791)*_17791)*((_17791*((_17791*6.0)-15.0))+1e+01))*((_15694+(_24002*((_16194+(_24001*((_18626+(_17761*(((_19684+_13274)+_11973)-_18626)))-_16194)))-_15694)))-_15597))));
_20190=_13136+(_17114*_17114);
_12915=_17114*_20823;
_7677=_15822*_11615;
}
highp float _19244=((pow(clamp((0.5*(_16305/sqrt(_13136)))+0.5,0.0,1.0),max(P.n0_gamma,0.01))-0.5)*(1.0+P.n0_contrast))+0.5;
vec3 _10936=P.n1_scale;
highp vec3 hp_copy_10936=_10936;
vec3 _24369=P.n1_rotation;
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
highp vec3 _6533=(((mat3(vec3(1.0,0.0,0.0),vec3(0.0,_16189,-_6395),vec3(0.0,_6395,_16189))*mat3(vec3(_18572,0.0,_6396),vec3(0.0,1.0,0.0),vec3(-_6396,0.0,_18572)))*mat3(vec3(_18573,-_6397,0.0),vec3(_6397,_18573,0.0),vec3(0.0,0.0,1.0)))*(_15083-P.n1_translation))/(max(abs(hp_copy_10936),vec3(1e-06))*((step(vec3(0.0),hp_copy_10936)*2.0)-vec3(1.0)));
highp float _19334=fract(P.n2_phase);
highp uint _22564=uint(int(floor(P.n2_seed)));
highp uint _9859=uint(clamp(floor(P.n2_loopCells+0.5),1.0,65536.0));
highp int _20737=int(clamp(floor(P.n2_octaves+0.5),1.0,16.0));
highp float _20824=clamp(P.n2_omega,0.0,1.0);
highp float _11616=clamp(P.n2_lacunarity,1.0,8.0);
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
highp uint _17234=((_8557 >> ((_8557 >> 28u)+4u)) ^ _8557)*277803737u;
highp uint _13980=((((_17234 >> 22u) ^ _17234)+(0u | hp_copy_7749))*747796405u)+2891336453u;
highp uint _17235=((_13980 >> ((_13980 >> 28u)+4u)) ^ _13980)*277803737u;
highp vec3 _24508=_6533*_15823;
highp float _14000=_19334*float(_18116);
highp vec3 _23078=floor(_24508);
highp vec3 _21402=_24508-_23078;
highp uvec3 _19222=uvec3(ivec3(_23078));
highp float _17530=floor(_14000);
highp float _17792=_14000-_17530;
highp uint _14533=uint(_17530) % _18116;
highp uint _9387=(_14533+1u) % _18116;
highp uint _17077=((_17235 >> 22u) ^ _17235)+_19222.x;
highp uint _13981=(_17077*747796405u)+2891336453u;
highp uint _17236=((_13981 >> ((_13981 >> 28u)+4u)) ^ _13981)*277803737u;
highp uint _13982=((_17077+1u)*747796405u)+2891336453u;
highp uint _17237=((_13982 >> ((_13982 >> 28u)+4u)) ^ _13982)*277803737u;
highp uint _13037=_19222.y;
highp uint _24308=((_17236 >> 22u) ^ _17236)+_13037;
highp uint _13983=(_24308*747796405u)+2891336453u;
highp uint _17238=((_13983 >> ((_13983 >> 28u)+4u)) ^ _13983)*277803737u;
highp uint _21238=((_17237 >> 22u) ^ _17237)+_13037;
highp uint _13984=(_21238*747796405u)+2891336453u;
highp uint _17239=((_13984 >> ((_13984 >> 28u)+4u)) ^ _13984)*277803737u;
highp uint _13985=((_24308+1u)*747796405u)+2891336453u;
highp uint _17240=((_13985 >> ((_13985 >> 28u)+4u)) ^ _13985)*277803737u;
highp uint _13986=((_21238+1u)*747796405u)+2891336453u;
highp uint _17241=((_13986 >> ((_13986 >> 28u)+4u)) ^ _13986)*277803737u;
highp uvec4 _9318=uvec4((_17238 >> 22u) ^ _17238,(_17239 >> 22u) ^ _17239,(_17240 >> 22u) ^ _17240,(_17241 >> 22u) ^ _17241);
highp uint _17496=_19222.z;
highp uint _10655=_9318.x+_17496;
highp uint _13987=(_10655*747796405u)+2891336453u;
highp uint _17242=((_13987 >> ((_13987 >> 28u)+4u)) ^ _13987)*277803737u;
highp uint _24309=_9318.y+_17496;
highp uint _13988=(_24309*747796405u)+2891336453u;
highp uint _17243=((_13988 >> ((_13988 >> 28u)+4u)) ^ _13988)*277803737u;
highp uint _24310=_9318.z+_17496;
highp uint _13989=(_24310*747796405u)+2891336453u;
highp uint _17244=((_13989 >> ((_13989 >> 28u)+4u)) ^ _13989)*277803737u;
highp uint _24311=_9318.w+_17496;
highp uint _13990=(_24311*747796405u)+2891336453u;
highp uint _17245=((_13990 >> ((_13990 >> 28u)+4u)) ^ _13990)*277803737u;
highp uvec4 _21227=uvec4((_17242 >> 22u) ^ _17242,(_17243 >> 22u) ^ _17243,(_17244 >> 22u) ^ _17244,(_17245 >> 22u) ^ _17245);
highp uint _13991=((_10655+1u)*747796405u)+2891336453u;
highp uint _17246=((_13991 >> ((_13991 >> 28u)+4u)) ^ _13991)*277803737u;
highp uint _13992=((_24309+1u)*747796405u)+2891336453u;
highp uint _17247=((_13992 >> ((_13992 >> 28u)+4u)) ^ _13992)*277803737u;
highp uint _13993=((_24310+1u)*747796405u)+2891336453u;
highp uint _17248=((_13993 >> ((_13993 >> 28u)+4u)) ^ _13993)*277803737u;
highp uint _13994=((_24311+1u)*747796405u)+2891336453u;
highp uint _17249=((_13994 >> ((_13994 >> 28u)+4u)) ^ _13994)*277803737u;
highp uvec4 _10306=uvec4((_17246 >> 22u) ^ _17246,(_17247 >> 22u) ^ _17247,(_17248 >> 22u) ^ _17248,(_17249 >> 22u) ^ _17249);
highp float _15511=_21402.x;
highp float _12965=_21402.y;
highp float _12966=_21402.z;
highp vec3 _10987=vec3(((_15511*_15511)*_15511)*((_15511*((_15511*6.0)-15.0))+1e+01),((_12965*_12965)*_12965)*((_12965*((_12965*6.0)-15.0))+1e+01),((_12966*_12966)*_12966)*((_12966*((_12966*6.0)-15.0))+1e+01));
highp uint _24976=_21227.x;
highp uint _13995=((_24976+_14533)*747796405u)+2891336453u;
highp uint _17250=((_13995 >> ((_13995 >> 28u)+4u)) ^ _13995)*277803737u;
highp uint _7658=((_17250 >> 22u) ^ _17250) >> 27u;
highp float _21397=(_7658<24u) ? _15511 : _12965;
highp float _17377=(_7658<16u) ? _12965 : _12966;
highp float _13417=(_7658<8u) ? _12966 : _17792;
highp float _19685;
if ((_7658 & 1u)==0u)
{
_19685=_21397;
}
else
{
_19685=-_21397;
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
highp float _7611=(_19685+_13275)+_11022;
highp uint _18265=_21227.y;
highp uint _13996=((_18265+_14533)*747796405u)+2891336453u;
highp uint _17251=((_13996 >> ((_13996 >> 28u)+4u)) ^ _13996)*277803737u;
highp float _24980=_15511-1.0;
highp uint _22600=((_17251 >> 22u) ^ _17251) >> 27u;
highp float _21398=(_22600<24u) ? _24980 : _12965;
highp float _17378=(_22600<16u) ? _12965 : _12966;
highp float _13418=(_22600<8u) ? _12966 : _17792;
highp float _19686;
if ((_22600 & 1u)==0u)
{
_19686=_21398;
}
else
{
_19686=-_21398;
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
highp float _24250=_7611+(_10987.x*(((_19686+_13276)+_11023)-_7611));
highp uint _24491=_21227.z;
highp uint _13997=((_24491+_14533)*747796405u)+2891336453u;
highp uint _17252=((_13997 >> ((_13997 >> 28u)+4u)) ^ _13997)*277803737u;
highp float _24981=_12965-1.0;
highp uint _22601=((_17252 >> 22u) ^ _17252) >> 27u;
highp float _21399=(_22601<24u) ? _15511 : _24981;
highp float _17379=(_22601<16u) ? _24981 : _12966;
highp float _13419=(_22601<8u) ? _12966 : _17792;
highp float _19687;
if ((_22601 & 1u)==0u)
{
_19687=_21399;
}
else
{
_19687=-_21399;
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
highp float _7612=(_19687+_13277)+_11024;
highp uint _18266=_21227.w;
highp uint _13998=((_18266+_14533)*747796405u)+2891336453u;
highp uint _17253=((_13998 >> ((_13998 >> 28u)+4u)) ^ _13998)*277803737u;
highp uint _7659=((_17253 >> 22u) ^ _17253) >> 27u;
highp float _21400=(_7659<24u) ? _24980 : _24981;
highp float _17380=(_7659<16u) ? _24981 : _12966;
highp float _13420=(_7659<8u) ? _12966 : _17792;
highp float _19688;
if ((_7659 & 1u)==0u)
{
_19688=_21400;
}
else
{
_19688=-_21400;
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
highp float _11974;
if ((_7659 & 4u)==0u)
{
_11974=_13420;
}
else
{
_11974=-_13420;
}
highp uint _24492=_10306.x;
highp uint _14001=((_24492+_14533)*747796405u)+2891336453u;
highp uint _17254=((_14001 >> ((_14001 >> 28u)+4u)) ^ _14001)*277803737u;
highp float _24982=_12966-1.0;
highp uint _22602=((_17254 >> 22u) ^ _17254) >> 27u;
highp float _21403=(_22602<24u) ? _15511 : _12965;
highp float _17381=(_22602<16u) ? _12965 : _24982;
highp float _13421=(_22602<8u) ? _24982 : _17792;
highp float _19689;
if ((_22602 & 1u)==0u)
{
_19689=_21403;
}
else
{
_19689=-_21403;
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
highp float _7613=(_19689+_13279)+_11025;
highp uint _18267=_10306.y;
highp uint _14002=((_18267+_14533)*747796405u)+2891336453u;
highp uint _17255=((_14002 >> ((_14002 >> 28u)+4u)) ^ _14002)*277803737u;
highp uint _7660=((_17255 >> 22u) ^ _17255) >> 27u;
highp float _21404=(_7660<24u) ? _24980 : _12965;
highp float _17382=(_7660<16u) ? _12965 : _24982;
highp float _13422=(_7660<8u) ? _24982 : _17792;
highp float _19690;
if ((_7660 & 1u)==0u)
{
_19690=_21404;
}
else
{
_19690=-_21404;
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
highp float _11975;
if ((_7660 & 4u)==0u)
{
_11975=_13422;
}
else
{
_11975=-_13422;
}
highp float _24252=_7613+(_10987.x*(((_19690+_13280)+_11975)-_7613));
highp uint _24493=_10306.z;
highp uint _14003=((_24493+_14533)*747796405u)+2891336453u;
highp uint _17256=((_14003 >> ((_14003 >> 28u)+4u)) ^ _14003)*277803737u;
highp uint _7661=((_17256 >> 22u) ^ _17256) >> 27u;
highp float _21405=(_7661<24u) ? _15511 : _24981;
highp float _17383=(_7661<16u) ? _24981 : _24982;
highp float _13423=(_7661<8u) ? _24982 : _17792;
highp float _19691;
if ((_7661 & 1u)==0u)
{
_19691=_21405;
}
else
{
_19691=-_21405;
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
highp float _7614=(_19691+_13281)+_11026;
highp uint _18268=_10306.w;
highp uint _14004=((_18268+_14533)*747796405u)+2891336453u;
highp uint _17257=((_14004 >> ((_14004 >> 28u)+4u)) ^ _14004)*277803737u;
highp uint _7662=((_17257 >> 22u) ^ _17257) >> 27u;
highp float _21406=(_7662<24u) ? _24980 : _24981;
highp float _17384=(_7662<16u) ? _24981 : _24982;
highp float _13424=(_7662<8u) ? _24982 : _17792;
highp float _19692;
if ((_7662 & 1u)==0u)
{
_19692=_21406;
}
else
{
_19692=-_21406;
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
highp float _11976;
if ((_7662 & 4u)==0u)
{
_11976=_13424;
}
else
{
_11976=-_13424;
}
highp float _15696=_24250+(_10987.y*((_7612+(_10987.x*(((_19688+_13278)+_11974)-_7612)))-_24250));
highp float _15598=_15696+(_10987.z*((_24252+(_10987.y*((_7614+(_10987.x*(((_19692+_13282)+_11976)-_7614)))-_24252)))-_15696));
highp float _8873=_17792-1.0;
highp uint _14005=((_24976+_9387)*747796405u)+2891336453u;
highp uint _17258=((_14005 >> ((_14005 >> 28u)+4u)) ^ _14005)*277803737u;
highp uint _7663=((_17258 >> 22u) ^ _17258) >> 27u;
highp float _21407=(_7663<24u) ? _15511 : _12965;
highp float _17385=(_7663<16u) ? _12965 : _12966;
highp float _13425=(_7663<8u) ? _12966 : _8873;
highp float _19693;
if ((_7663 & 1u)==0u)
{
_19693=_21407;
}
else
{
_19693=-_21407;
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
highp float _11914;
if ((_7663 & 4u)==0u)
{
_11914=_13425;
}
else
{
_11914=-_13425;
}
highp float _18627=(_19693+_13283)+_11914;
highp uint _14008=((_18265+_9387)*747796405u)+2891336453u;
highp uint _17259=((_14008 >> ((_14008 >> 28u)+4u)) ^ _14008)*277803737u;
highp uint _7666=((_17259 >> 22u) ^ _17259) >> 27u;
highp float _21408=(_7666<24u) ? _24980 : _12965;
highp float _17386=(_7666<16u) ? _12965 : _12966;
highp float _13426=(_7666<8u) ? _12966 : _8873;
highp float _19694;
if ((_7666 & 1u)==0u)
{
_19694=_21408;
}
else
{
_19694=-_21408;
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
highp float _11977;
if ((_7666 & 4u)==0u)
{
_11977=_13426;
}
else
{
_11977=-_13426;
}
highp float _16195=_18627+(_10987.x*(((_19694+_13284)+_11977)-_18627));
highp uint _14009=((_24491+_9387)*747796405u)+2891336453u;
highp uint _17260=((_14009 >> ((_14009 >> 28u)+4u)) ^ _14009)*277803737u;
highp uint _7667=((_17260 >> 22u) ^ _17260) >> 27u;
highp float _21409=(_7667<24u) ? _15511 : _24981;
highp float _17387=(_7667<16u) ? _24981 : _12966;
highp float _13427=(_7667<8u) ? _12966 : _8873;
highp float _19695;
if ((_7667 & 1u)==0u)
{
_19695=_21409;
}
else
{
_19695=-_21409;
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
highp float _11915;
if ((_7667 & 4u)==0u)
{
_11915=_13427;
}
else
{
_11915=-_13427;
}
highp float _18628=(_19695+_13285)+_11915;
highp uint _14010=((_18266+_9387)*747796405u)+2891336453u;
highp uint _17261=((_14010 >> ((_14010 >> 28u)+4u)) ^ _14010)*277803737u;
highp uint _7668=((_17261 >> 22u) ^ _17261) >> 27u;
highp float _21410=(_7668<24u) ? _24980 : _24981;
highp float _17388=(_7668<16u) ? _24981 : _12966;
highp float _13428=(_7668<8u) ? _12966 : _8873;
highp float _19696;
if ((_7668 & 1u)==0u)
{
_19696=_21410;
}
else
{
_19696=-_21410;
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
highp float _11978;
if ((_7668 & 4u)==0u)
{
_11978=_13428;
}
else
{
_11978=-_13428;
}
highp uint _14011=((_24492+_9387)*747796405u)+2891336453u;
highp uint _17262=((_14011 >> ((_14011 >> 28u)+4u)) ^ _14011)*277803737u;
highp uint _7669=((_17262 >> 22u) ^ _17262) >> 27u;
highp float _21411=(_7669<24u) ? _15511 : _12965;
highp float _17389=(_7669<16u) ? _12965 : _24982;
highp float _13429=(_7669<8u) ? _24982 : _8873;
highp float _19697;
if ((_7669 & 1u)==0u)
{
_19697=_21411;
}
else
{
_19697=-_21411;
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
highp float _11916;
if ((_7669 & 4u)==0u)
{
_11916=_13429;
}
else
{
_11916=-_13429;
}
highp float _18629=(_19697+_13287)+_11916;
highp uint _14012=((_18267+_9387)*747796405u)+2891336453u;
highp uint _17263=((_14012 >> ((_14012 >> 28u)+4u)) ^ _14012)*277803737u;
highp uint _7670=((_17263 >> 22u) ^ _17263) >> 27u;
highp float _21412=(_7670<24u) ? _24980 : _12965;
highp float _17390=(_7670<16u) ? _12965 : _24982;
highp float _13430=(_7670<8u) ? _24982 : _8873;
highp float _19698;
if ((_7670 & 1u)==0u)
{
_19698=_21412;
}
else
{
_19698=-_21412;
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
highp float _11979;
if ((_7670 & 4u)==0u)
{
_11979=_13430;
}
else
{
_11979=-_13430;
}
highp float _16197=_18629+(_10987.x*(((_19698+_13288)+_11979)-_18629));
highp uint _14013=((_24493+_9387)*747796405u)+2891336453u;
highp uint _17264=((_14013 >> ((_14013 >> 28u)+4u)) ^ _14013)*277803737u;
highp uint _7671=((_17264 >> 22u) ^ _17264) >> 27u;
highp float _21413=(_7671<24u) ? _15511 : _24981;
highp float _17391=(_7671<16u) ? _24981 : _24982;
highp float _13431=(_7671<8u) ? _24982 : _8873;
highp float _19699;
if ((_7671 & 1u)==0u)
{
_19699=_21413;
}
else
{
_19699=-_21413;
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
highp float _11917;
if ((_7671 & 4u)==0u)
{
_11917=_13431;
}
else
{
_11917=-_13431;
}
highp float _18630=(_19699+_13289)+_11917;
highp uint _14014=((_18268+_9387)*747796405u)+2891336453u;
highp uint _17265=((_14014 >> ((_14014 >> 28u)+4u)) ^ _14014)*277803737u;
highp uint _7672=((_17265 >> 22u) ^ _17265) >> 27u;
highp float _21414=(_7672<24u) ? _24980 : _24981;
highp float _17392=(_7672<16u) ? _24981 : _24982;
highp float _13432=(_7672<8u) ? _24982 : _8873;
highp float _19700;
if ((_7672 & 1u)==0u)
{
_19700=_21414;
}
else
{
_19700=-_21414;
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
highp float _11980;
if ((_7672 & 4u)==0u)
{
_11980=_13432;
}
else
{
_11980=-_13432;
}
highp float _15698=_16195+(_10987.y*((_18628+(_10987.x*(((_19696+_13286)+_11978)-_18628)))-_16195));
_20115=_16306+(_17115*(_15598+((((_17792*_17792)*_17792)*((_17792*((_17792*6.0)-15.0))+1e+01))*((_15698+(_10987.z*((_16197+(_10987.y*((_18630+(_10987.x*(((_19700+_13290)+_11980)-_18630)))-_16197)))-_15698)))-_15598))));
_20191=_13137+(_17115*_17115);
_12916=_17115*_20824;
_7678=_15823*_11616;
}
highp float _19245=((pow(clamp((0.5*(_16306/sqrt(_13137)))+0.5,0.0,1.0),max(P.n2_gamma,0.01))-0.5)*(1.0+P.n2_contrast))+0.5;
vec3 _10937=P.n3_scale;
highp vec3 hp_copy_10937=_10937;
vec3 _24370=P.n3_rotation;
highp vec3 hp_copy_24370=_24370;
highp vec3 _9551=radians(hp_copy_24370);
highp float _15024=_9551.x;
highp float _16190=cos(_15024);
highp float _6398=sin(_15024);
highp float _18356=_9551.y;
highp float _18574=cos(_18356);
highp float _6399=sin(_18356);
highp float _18357=_9551.z;
highp float _18575=cos(_18357);
highp float _6400=sin(_18357);
highp vec3 _6534=(((mat3(vec3(1.0,0.0,0.0),vec3(0.0,_16190,-_6398),vec3(0.0,_6398,_16190))*mat3(vec3(_18574,0.0,_6399),vec3(0.0,1.0,0.0),vec3(-_6399,0.0,_18574)))*mat3(vec3(_18575,-_6400,0.0),vec3(_6400,_18575,0.0),vec3(0.0,0.0,1.0)))*(_15083-P.n3_translation))/(max(abs(hp_copy_10937),vec3(1e-06))*((step(vec3(0.0),hp_copy_10937)*2.0)-vec3(1.0)));
highp float _19337=fract(P.n4_phase);
highp uint _22565=uint(int(floor(P.n4_seed)));
highp uint _9860=uint(clamp(floor(P.n4_loopCells+0.5),1.0,65536.0));
highp int _20738=int(clamp(floor(P.n4_octaves+0.5),1.0,16.0));
highp float _20825=clamp(P.n4_omega,0.0,1.0);
highp float _11617=clamp(P.n4_lacunarity,1.0,8.0);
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
highp float _7697;
highp float _12917;
highp float _20116;
highp float _20194;
for (; _9828<16; _13138=_20194,_16307=_20116,_17116=_12917,_15824=_7697,_9828++)
{
if (_9828>=_20738)
{
break;
}
uint _7750=uint(_9828);
highp uint hp_copy_7750=_7750;
highp uint _18117=_9860 << _7750;
highp uint _8558=(_22565*747796405u)+2891336453u;
highp uint _17266=((_8558 >> ((_8558 >> 28u)+4u)) ^ _8558)*277803737u;
highp uint _14015=((((_17266 >> 22u) ^ _17266)+(0u | hp_copy_7750))*747796405u)+2891336453u;
highp uint _17267=((_14015 >> ((_14015 >> 28u)+4u)) ^ _14015)*277803737u;
highp vec3 _24509=_6534*_15824;
highp float _14017=_19337*float(_18117);
highp vec3 _23079=floor(_24509);
highp vec3 _21415=_24509-_23079;
highp uvec3 _19223=uvec3(ivec3(_23079));
highp float _17531=floor(_14017);
highp float _17793=_14017-_17531;
highp uint _14534=uint(_17531) % _18117;
highp uint _9388=(_14534+1u) % _18117;
highp uint _17078=((_17267 >> 22u) ^ _17267)+_19223.x;
highp uint _14018=(_17078*747796405u)+2891336453u;
highp uint _17268=((_14018 >> ((_14018 >> 28u)+4u)) ^ _14018)*277803737u;
highp uint _14019=((_17078+1u)*747796405u)+2891336453u;
highp uint _17269=((_14019 >> ((_14019 >> 28u)+4u)) ^ _14019)*277803737u;
highp uint _13041=_19223.y;
highp uint _24314=((_17268 >> 22u) ^ _17268)+_13041;
highp uint _14020=(_24314*747796405u)+2891336453u;
highp uint _17270=((_14020 >> ((_14020 >> 28u)+4u)) ^ _14020)*277803737u;
highp uint _21246=((_17269 >> 22u) ^ _17269)+_13041;
highp uint _14021=(_21246*747796405u)+2891336453u;
highp uint _17271=((_14021 >> ((_14021 >> 28u)+4u)) ^ _14021)*277803737u;
highp uint _14022=((_24314+1u)*747796405u)+2891336453u;
highp uint _17272=((_14022 >> ((_14022 >> 28u)+4u)) ^ _14022)*277803737u;
highp uint _14023=((_21246+1u)*747796405u)+2891336453u;
highp uint _17273=((_14023 >> ((_14023 >> 28u)+4u)) ^ _14023)*277803737u;
highp uvec4 _9319=uvec4((_17270 >> 22u) ^ _17270,(_17271 >> 22u) ^ _17271,(_17272 >> 22u) ^ _17272,(_17273 >> 22u) ^ _17273);
highp uint _17497=_19223.z;
highp uint _10656=_9319.x+_17497;
highp uint _14024=(_10656*747796405u)+2891336453u;
highp uint _17274=((_14024 >> ((_14024 >> 28u)+4u)) ^ _14024)*277803737u;
highp uint _24315=_9319.y+_17497;
highp uint _14025=(_24315*747796405u)+2891336453u;
highp uint _17275=((_14025 >> ((_14025 >> 28u)+4u)) ^ _14025)*277803737u;
highp uint _24316=_9319.z+_17497;
highp uint _14026=(_24316*747796405u)+2891336453u;
highp uint _17276=((_14026 >> ((_14026 >> 28u)+4u)) ^ _14026)*277803737u;
highp uint _24317=_9319.w+_17497;
highp uint _14027=(_24317*747796405u)+2891336453u;
highp uint _17277=((_14027 >> ((_14027 >> 28u)+4u)) ^ _14027)*277803737u;
highp uvec4 _21249=uvec4((_17274 >> 22u) ^ _17274,(_17275 >> 22u) ^ _17275,(_17276 >> 22u) ^ _17276,(_17277 >> 22u) ^ _17277);
highp uint _14028=((_10656+1u)*747796405u)+2891336453u;
highp uint _17278=((_14028 >> ((_14028 >> 28u)+4u)) ^ _14028)*277803737u;
highp uint _14029=((_24315+1u)*747796405u)+2891336453u;
highp uint _17279=((_14029 >> ((_14029 >> 28u)+4u)) ^ _14029)*277803737u;
highp uint _14030=((_24316+1u)*747796405u)+2891336453u;
highp uint _17280=((_14030 >> ((_14030 >> 28u)+4u)) ^ _14030)*277803737u;
highp uint _14031=((_24317+1u)*747796405u)+2891336453u;
highp uint _17281=((_14031 >> ((_14031 >> 28u)+4u)) ^ _14031)*277803737u;
highp uvec4 _10307=uvec4((_17278 >> 22u) ^ _17278,(_17279 >> 22u) ^ _17279,(_17280 >> 22u) ^ _17280,(_17281 >> 22u) ^ _17281);
highp float _15512=_21415.x;
highp float _12967=_21415.y;
highp float _12968=_21415.z;
highp vec3 _10988=vec3(((_15512*_15512)*_15512)*((_15512*((_15512*6.0)-15.0))+1e+01),((_12967*_12967)*_12967)*((_12967*((_12967*6.0)-15.0))+1e+01),((_12968*_12968)*_12968)*((_12968*((_12968*6.0)-15.0))+1e+01));
highp uint _24983=_21249.x;
highp uint _14032=((_24983+_14534)*747796405u)+2891336453u;
highp uint _17282=((_14032 >> ((_14032 >> 28u)+4u)) ^ _14032)*277803737u;
highp uint _7675=((_17282 >> 22u) ^ _17282) >> 27u;
highp float _21416=(_7675<24u) ? _15512 : _12967;
highp float _17393=(_7675<16u) ? _12967 : _12968;
highp float _13433=(_7675<8u) ? _12968 : _17793;
highp float _19701;
if ((_7675 & 1u)==0u)
{
_19701=_21416;
}
else
{
_19701=-_21416;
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
highp float _7615=(_19701+_13291)+_11027;
highp uint _18269=_21249.y;
highp uint _14033=((_18269+_14534)*747796405u)+2891336453u;
highp uint _17286=((_14033 >> ((_14033 >> 28u)+4u)) ^ _14033)*277803737u;
highp float _24984=_15512-1.0;
highp uint _22603=((_17286 >> 22u) ^ _17286) >> 27u;
highp float _21417=(_22603<24u) ? _24984 : _12967;
highp float _17394=(_22603<16u) ? _12967 : _12968;
highp float _13434=(_22603<8u) ? _12968 : _17793;
highp float _19702;
if ((_22603 & 1u)==0u)
{
_19702=_21417;
}
else
{
_19702=-_21417;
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
highp float _24253=_7615+(_10988.x*(((_19702+_13292)+_11028)-_7615));
highp uint _24494=_21249.z;
highp uint _14034=((_24494+_14534)*747796405u)+2891336453u;
highp uint _17287=((_14034 >> ((_14034 >> 28u)+4u)) ^ _14034)*277803737u;
highp float _24985=_12967-1.0;
highp uint _22604=((_17287 >> 22u) ^ _17287) >> 27u;
highp float _21418=(_22604<24u) ? _15512 : _24985;
highp float _17395=(_22604<16u) ? _24985 : _12968;
highp float _13435=(_22604<8u) ? _12968 : _17793;
highp float _19703;
if ((_22604 & 1u)==0u)
{
_19703=_21418;
}
else
{
_19703=-_21418;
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
highp float _7616=(_19703+_13293)+_11029;
highp uint _18270=_21249.w;
highp uint _14035=((_18270+_14534)*747796405u)+2891336453u;
highp uint _17288=((_14035 >> ((_14035 >> 28u)+4u)) ^ _14035)*277803737u;
highp uint _7681=((_17288 >> 22u) ^ _17288) >> 27u;
highp float _21419=(_7681<24u) ? _24984 : _24985;
highp float _17396=(_7681<16u) ? _24985 : _12968;
highp float _13436=(_7681<8u) ? _12968 : _17793;
highp float _19704;
if ((_7681 & 1u)==0u)
{
_19704=_21419;
}
else
{
_19704=-_21419;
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
highp float _11981;
if ((_7681 & 4u)==0u)
{
_11981=_13436;
}
else
{
_11981=-_13436;
}
highp uint _24495=_10307.x;
highp uint _14036=((_24495+_14534)*747796405u)+2891336453u;
highp uint _17289=((_14036 >> ((_14036 >> 28u)+4u)) ^ _14036)*277803737u;
highp float _24986=_12968-1.0;
highp uint _22605=((_17289 >> 22u) ^ _17289) >> 27u;
highp float _21420=(_22605<24u) ? _15512 : _12967;
highp float _17397=(_22605<16u) ? _12967 : _24986;
highp float _13437=(_22605<8u) ? _24986 : _17793;
highp float _19705;
if ((_22605 & 1u)==0u)
{
_19705=_21420;
}
else
{
_19705=-_21420;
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
highp float _7617=(_19705+_13295)+_11030;
highp uint _18271=_10307.y;
highp uint _14037=((_18271+_14534)*747796405u)+2891336453u;
highp uint _17290=((_14037 >> ((_14037 >> 28u)+4u)) ^ _14037)*277803737u;
highp uint _7682=((_17290 >> 22u) ^ _17290) >> 27u;
highp float _21421=(_7682<24u) ? _24984 : _12967;
highp float _17398=(_7682<16u) ? _12967 : _24986;
highp float _13438=(_7682<8u) ? _24986 : _17793;
highp float _19706;
if ((_7682 & 1u)==0u)
{
_19706=_21421;
}
else
{
_19706=-_21421;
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
highp float _11982;
if ((_7682 & 4u)==0u)
{
_11982=_13438;
}
else
{
_11982=-_13438;
}
highp float _24255=_7617+(_10988.x*(((_19706+_13296)+_11982)-_7617));
highp uint _24496=_10307.z;
highp uint _14038=((_24496+_14534)*747796405u)+2891336453u;
highp uint _17291=((_14038 >> ((_14038 >> 28u)+4u)) ^ _14038)*277803737u;
highp uint _7683=((_17291 >> 22u) ^ _17291) >> 27u;
highp float _21422=(_7683<24u) ? _15512 : _24985;
highp float _17399=(_7683<16u) ? _24985 : _24986;
highp float _13439=(_7683<8u) ? _24986 : _17793;
highp float _19713;
if ((_7683 & 1u)==0u)
{
_19713=_21422;
}
else
{
_19713=-_21422;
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
highp float _7618=(_19713+_13297)+_11031;
highp uint _18272=_10307.w;
highp uint _14039=((_18272+_14534)*747796405u)+2891336453u;
highp uint _17292=((_14039 >> ((_14039 >> 28u)+4u)) ^ _14039)*277803737u;
highp uint _7684=((_17292 >> 22u) ^ _17292) >> 27u;
highp float _21423=(_7684<24u) ? _24984 : _24985;
highp float _17400=(_7684<16u) ? _24985 : _24986;
highp float _13440=(_7684<8u) ? _24986 : _17793;
highp float _19714;
if ((_7684 & 1u)==0u)
{
_19714=_21423;
}
else
{
_19714=-_21423;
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
highp float _11983;
if ((_7684 & 4u)==0u)
{
_11983=_13440;
}
else
{
_11983=-_13440;
}
highp float _15700=_24253+(_10988.y*((_7616+(_10988.x*(((_19704+_13294)+_11981)-_7616)))-_24253));
highp float _15599=_15700+(_10988.z*((_24255+(_10988.y*((_7618+(_10988.x*(((_19714+_13298)+_11983)-_7618)))-_24255)))-_15700));
highp float _8874=_17793-1.0;
highp uint _14040=((_24983+_9388)*747796405u)+2891336453u;
highp uint _17293=((_14040 >> ((_14040 >> 28u)+4u)) ^ _14040)*277803737u;
highp uint _7685=((_17293 >> 22u) ^ _17293) >> 27u;
highp float _21424=(_7685<24u) ? _15512 : _12967;
highp float _17401=(_7685<16u) ? _12967 : _12968;
highp float _13441=(_7685<8u) ? _12968 : _8874;
highp float _19715;
if ((_7685 & 1u)==0u)
{
_19715=_21424;
}
else
{
_19715=-_21424;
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
highp float _11918;
if ((_7685 & 4u)==0u)
{
_11918=_13441;
}
else
{
_11918=-_13441;
}
highp float _18631=(_19715+_13299)+_11918;
highp uint _14041=((_18269+_9388)*747796405u)+2891336453u;
highp uint _17294=((_14041 >> ((_14041 >> 28u)+4u)) ^ _14041)*277803737u;
highp uint _7686=((_17294 >> 22u) ^ _17294) >> 27u;
highp float _21425=(_7686<24u) ? _24984 : _12967;
highp float _17402=(_7686<16u) ? _12967 : _12968;
highp float _13442=(_7686<8u) ? _12968 : _8874;
highp float _19716;
if ((_7686 & 1u)==0u)
{
_19716=_21425;
}
else
{
_19716=-_21425;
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
highp float _11984;
if ((_7686 & 4u)==0u)
{
_11984=_13442;
}
else
{
_11984=-_13442;
}
highp float _16198=_18631+(_10988.x*(((_19716+_13300)+_11984)-_18631));
highp uint _14042=((_24494+_9388)*747796405u)+2891336453u;
highp uint _17295=((_14042 >> ((_14042 >> 28u)+4u)) ^ _14042)*277803737u;
highp uint _7687=((_17295 >> 22u) ^ _17295) >> 27u;
highp float _21426=(_7687<24u) ? _15512 : _24985;
highp float _17403=(_7687<16u) ? _24985 : _12968;
highp float _13443=(_7687<8u) ? _12968 : _8874;
highp float _19717;
if ((_7687 & 1u)==0u)
{
_19717=_21426;
}
else
{
_19717=-_21426;
}
highp float _13301;
if ((_7687 & 2u)==0u)
{
_13301=_17403;
}
else
{
_13301=-_17403;
}
highp float _11919;
if ((_7687 & 4u)==0u)
{
_11919=_13443;
}
else
{
_11919=-_13443;
}
highp float _18632=(_19717+_13301)+_11919;
highp uint _14043=((_18270+_9388)*747796405u)+2891336453u;
highp uint _17296=((_14043 >> ((_14043 >> 28u)+4u)) ^ _14043)*277803737u;
highp uint _7688=((_17296 >> 22u) ^ _17296) >> 27u;
highp float _21427=(_7688<24u) ? _24984 : _24985;
highp float _17404=(_7688<16u) ? _24985 : _12968;
highp float _13444=(_7688<8u) ? _12968 : _8874;
highp float _19718;
if ((_7688 & 1u)==0u)
{
_19718=_21427;
}
else
{
_19718=-_21427;
}
highp float _13302;
if ((_7688 & 2u)==0u)
{
_13302=_17404;
}
else
{
_13302=-_17404;
}
highp float _11985;
if ((_7688 & 4u)==0u)
{
_11985=_13444;
}
else
{
_11985=-_13444;
}
highp uint _14044=((_24495+_9388)*747796405u)+2891336453u;
highp uint _17297=((_14044 >> ((_14044 >> 28u)+4u)) ^ _14044)*277803737u;
highp uint _7689=((_17297 >> 22u) ^ _17297) >> 27u;
highp float _21428=(_7689<24u) ? _15512 : _12967;
highp float _17405=(_7689<16u) ? _12967 : _24986;
highp float _13445=(_7689<8u) ? _24986 : _8874;
highp float _19719;
if ((_7689 & 1u)==0u)
{
_19719=_21428;
}
else
{
_19719=-_21428;
}
highp float _13303;
if ((_7689 & 2u)==0u)
{
_13303=_17405;
}
else
{
_13303=-_17405;
}
highp float _11920;
if ((_7689 & 4u)==0u)
{
_11920=_13445;
}
else
{
_11920=-_13445;
}
highp float _18633=(_19719+_13303)+_11920;
highp uint _14045=((_18271+_9388)*747796405u)+2891336453u;
highp uint _17298=((_14045 >> ((_14045 >> 28u)+4u)) ^ _14045)*277803737u;
highp uint _7690=((_17298 >> 22u) ^ _17298) >> 27u;
highp float _21429=(_7690<24u) ? _24984 : _12967;
highp float _17412=(_7690<16u) ? _12967 : _24986;
highp float _13446=(_7690<8u) ? _24986 : _8874;
highp float _19720;
if ((_7690 & 1u)==0u)
{
_19720=_21429;
}
else
{
_19720=-_21429;
}
highp float _13304;
if ((_7690 & 2u)==0u)
{
_13304=_17412;
}
else
{
_13304=-_17412;
}
highp float _11986;
if ((_7690 & 4u)==0u)
{
_11986=_13446;
}
else
{
_11986=-_13446;
}
highp float _16200=_18633+(_10988.x*(((_19720+_13304)+_11986)-_18633));
highp uint _14046=((_24496+_9388)*747796405u)+2891336453u;
highp uint _17300=((_14046 >> ((_14046 >> 28u)+4u)) ^ _14046)*277803737u;
highp uint _7691=((_17300 >> 22u) ^ _17300) >> 27u;
highp float _21430=(_7691<24u) ? _15512 : _24985;
highp float _17413=(_7691<16u) ? _24985 : _24986;
highp float _13447=(_7691<8u) ? _24986 : _8874;
highp float _19721;
if ((_7691 & 1u)==0u)
{
_19721=_21430;
}
else
{
_19721=-_21430;
}
highp float _13305;
if ((_7691 & 2u)==0u)
{
_13305=_17413;
}
else
{
_13305=-_17413;
}
highp float _11921;
if ((_7691 & 4u)==0u)
{
_11921=_13447;
}
else
{
_11921=-_13447;
}
highp float _18634=(_19721+_13305)+_11921;
highp uint _14047=((_18272+_9388)*747796405u)+2891336453u;
highp uint _17301=((_14047 >> ((_14047 >> 28u)+4u)) ^ _14047)*277803737u;
highp uint _7692=((_17301 >> 22u) ^ _17301) >> 27u;
highp float _21431=(_7692<24u) ? _24984 : _24985;
highp float _17414=(_7692<16u) ? _24985 : _24986;
highp float _13448=(_7692<8u) ? _24986 : _8874;
highp float _19722;
if ((_7692 & 1u)==0u)
{
_19722=_21431;
}
else
{
_19722=-_21431;
}
highp float _13306;
if ((_7692 & 2u)==0u)
{
_13306=_17414;
}
else
{
_13306=-_17414;
}
highp float _11987;
if ((_7692 & 4u)==0u)
{
_11987=_13448;
}
else
{
_11987=-_13448;
}
highp float _15702=_16198+(_10988.y*((_18632+(_10988.x*(((_19718+_13302)+_11985)-_18632)))-_16198));
_20116=_16307+(_17116*(_15599+((((_17793*_17793)*_17793)*((_17793*((_17793*6.0)-15.0))+1e+01))*((_15702+(_10988.z*((_16200+(_10988.y*((_18634+(_10988.x*(((_19722+_13306)+_11987)-_18634)))-_16200)))-_15702)))-_15599))));
_20194=_13138+(_17116*_17116);
_12917=_17116*_20825;
_7697=_15824*_11617;
}
highp float _19246=((pow(clamp((0.5*(_16307/sqrt(_13138)))+0.5,0.0,1.0),max(P.n4_gamma,0.01))-0.5)*(1.0+P.n4_contrast))+0.5;
vec3 _24909=P.n6_scale;
highp vec3 hp_copy_24909=_24909;
vec3 _24371=P.n6_rotation;
highp vec3 hp_copy_24371=_24371;
highp vec3 _9552=radians(hp_copy_24371);
highp float _15025=_9552.x;
highp float _16191=cos(_15025);
highp float _6401=sin(_15025);
highp float _18358=_9552.y;
highp float _18576=cos(_18358);
highp float _6402=sin(_18358);
highp float _18359=_9552.z;
highp float _18577=cos(_18359);
highp float _6403=sin(_18359);
highp vec3 _6535=(((mat3(vec3(1.0,0.0,0.0),vec3(0.0,_16191,-_6401),vec3(0.0,_6401,_16191))*mat3(vec3(_18576,0.0,_6402),vec3(0.0,1.0,0.0),vec3(-_6402,0.0,_18576)))*mat3(vec3(_18577,-_6403,0.0),vec3(_6403,_18577,0.0),vec3(0.0,0.0,1.0)))*(_15083-P.n6_translation))/(max(abs(hp_copy_24909),vec3(1e-06))*((step(vec3(0.0),hp_copy_24909)*2.0)-vec3(1.0)));
highp float _19339=fract(P.n7_phase);
highp uint _22566=uint(int(floor(P.n7_seed)));
highp uint _9861=uint(clamp(floor(P.n7_loopCells+0.5),1.0,65536.0));
highp int _20739=int(clamp(floor(P.n7_octaves+0.5),1.0,16.0));
highp float _20826=clamp(P.n7_omega,0.0,1.0);
highp float _11618=clamp(P.n7_lacunarity,1.0,8.0);
int _9829;
highp float _13139;
highp float _15825;
highp float _16308;
highp float _17117;
_13139=0.0;
_16308=0.0;
_17117=1.0;
_15825=1.0;
_9829=0;
highp float _7716;
highp float _12918;
highp float _20117;
highp float _20196;
for (; _9829<16; _13139=_20196,_16308=_20117,_17117=_12918,_15825=_7716,_9829++)
{
if (_9829>=_20739)
{
break;
}
uint _7751=uint(_9829);
highp uint hp_copy_7751=_7751;
highp uint _18118=_9861 << _7751;
highp uint _8559=(_22566*747796405u)+2891336453u;
highp uint _17303=((_8559 >> ((_8559 >> 28u)+4u)) ^ _8559)*277803737u;
highp uint _14048=((((_17303 >> 22u) ^ _17303)+(0u | hp_copy_7751))*747796405u)+2891336453u;
highp uint _17304=((_14048 >> ((_14048 >> 28u)+4u)) ^ _14048)*277803737u;
highp vec3 _24510=_6535*_15825;
highp float _14050=_19339*float(_18118);
highp vec3 _23080=floor(_24510);
highp vec3 _21432=_24510-_23080;
highp uvec3 _19224=uvec3(ivec3(_23080));
highp float _17532=floor(_14050);
highp float _17794=_14050-_17532;
highp uint _14535=uint(_17532) % _18118;
highp uint _9389=(_14535+1u) % _18118;
highp uint _17079=((_17304 >> 22u) ^ _17304)+_19224.x;
highp uint _14051=(_17079*747796405u)+2891336453u;
highp uint _17305=((_14051 >> ((_14051 >> 28u)+4u)) ^ _14051)*277803737u;
highp uint _14052=((_17079+1u)*747796405u)+2891336453u;
highp uint _17306=((_14052 >> ((_14052 >> 28u)+4u)) ^ _14052)*277803737u;
highp uint _13045=_19224.y;
highp uint _24320=((_17305 >> 22u) ^ _17305)+_13045;
highp uint _14053=(_24320*747796405u)+2891336453u;
highp uint _17307=((_14053 >> ((_14053 >> 28u)+4u)) ^ _14053)*277803737u;
highp uint _21255=((_17306 >> 22u) ^ _17306)+_13045;
highp uint _14057=(_21255*747796405u)+2891336453u;
highp uint _17308=((_14057 >> ((_14057 >> 28u)+4u)) ^ _14057)*277803737u;
highp uint _14058=((_24320+1u)*747796405u)+2891336453u;
highp uint _17309=((_14058 >> ((_14058 >> 28u)+4u)) ^ _14058)*277803737u;
highp uint _14059=((_21255+1u)*747796405u)+2891336453u;
highp uint _17310=((_14059 >> ((_14059 >> 28u)+4u)) ^ _14059)*277803737u;
highp uvec4 _9320=uvec4((_17307 >> 22u) ^ _17307,(_17308 >> 22u) ^ _17308,(_17309 >> 22u) ^ _17309,(_17310 >> 22u) ^ _17310);
highp uint _17498=_19224.z;
highp uint _10657=_9320.x+_17498;
highp uint _14060=(_10657*747796405u)+2891336453u;
highp uint _17311=((_14060 >> ((_14060 >> 28u)+4u)) ^ _14060)*277803737u;
highp uint _24321=_9320.y+_17498;
highp uint _14061=(_24321*747796405u)+2891336453u;
highp uint _17312=((_14061 >> ((_14061 >> 28u)+4u)) ^ _14061)*277803737u;
highp uint _24322=_9320.z+_17498;
highp uint _14062=(_24322*747796405u)+2891336453u;
highp uint _17313=((_14062 >> ((_14062 >> 28u)+4u)) ^ _14062)*277803737u;
highp uint _24323=_9320.w+_17498;
highp uint _14063=(_24323*747796405u)+2891336453u;
highp uint _17314=((_14063 >> ((_14063 >> 28u)+4u)) ^ _14063)*277803737u;
highp uvec4 _21258=uvec4((_17311 >> 22u) ^ _17311,(_17312 >> 22u) ^ _17312,(_17313 >> 22u) ^ _17313,(_17314 >> 22u) ^ _17314);
highp uint _14065=((_10657+1u)*747796405u)+2891336453u;
highp uint _17315=((_14065 >> ((_14065 >> 28u)+4u)) ^ _14065)*277803737u;
highp uint _14066=((_24321+1u)*747796405u)+2891336453u;
highp uint _17316=((_14066 >> ((_14066 >> 28u)+4u)) ^ _14066)*277803737u;
highp uint _14067=((_24322+1u)*747796405u)+2891336453u;
highp uint _17317=((_14067 >> ((_14067 >> 28u)+4u)) ^ _14067)*277803737u;
highp uint _14179=((_24323+1u)*747796405u)+2891336453u;
highp uint _17318=((_14179 >> ((_14179 >> 28u)+4u)) ^ _14179)*277803737u;
highp uvec4 _10308=uvec4((_17315 >> 22u) ^ _17315,(_17316 >> 22u) ^ _17316,(_17317 >> 22u) ^ _17317,(_17318 >> 22u) ^ _17318);
highp float _15513=_21432.x;
highp float _12969=_21432.y;
highp float _12970=_21432.z;
highp vec3 _10989=vec3(((_15513*_15513)*_15513)*((_15513*((_15513*6.0)-15.0))+1e+01),((_12969*_12969)*_12969)*((_12969*((_12969*6.0)-15.0))+1e+01),((_12970*_12970)*_12970)*((_12970*((_12970*6.0)-15.0))+1e+01));
highp uint _24987=_21258.x;
highp uint _14181=((_24987+_14535)*747796405u)+2891336453u;
highp uint _17319=((_14181 >> ((_14181 >> 28u)+4u)) ^ _14181)*277803737u;
highp uint _7698=((_17319 >> 22u) ^ _17319) >> 27u;
highp float _21433=(_7698<24u) ? _15513 : _12969;
highp float _17417=(_7698<16u) ? _12969 : _12970;
highp float _13449=(_7698<8u) ? _12970 : _17794;
highp float _19725;
if ((_7698 & 1u)==0u)
{
_19725=_21433;
}
else
{
_19725=-_21433;
}
highp float _13307;
if ((_7698 & 2u)==0u)
{
_13307=_17417;
}
else
{
_13307=-_17417;
}
highp float _11032;
if ((_7698 & 4u)==0u)
{
_11032=_13449;
}
else
{
_11032=-_13449;
}
highp float _7619=(_19725+_13307)+_11032;
highp uint _18273=_21258.y;
highp uint _14183=((_18273+_14535)*747796405u)+2891336453u;
highp uint _17320=((_14183 >> ((_14183 >> 28u)+4u)) ^ _14183)*277803737u;
highp float _24988=_15513-1.0;
highp uint _22610=((_17320 >> 22u) ^ _17320) >> 27u;
highp float _21434=(_22610<24u) ? _24988 : _12969;
highp float _17418=(_22610<16u) ? _12969 : _12970;
highp float _13450=(_22610<8u) ? _12970 : _17794;
highp float _19726;
if ((_22610 & 1u)==0u)
{
_19726=_21434;
}
else
{
_19726=-_21434;
}
highp float _13308;
if ((_22610 & 2u)==0u)
{
_13308=_17418;
}
else
{
_13308=-_17418;
}
highp float _11033;
if ((_22610 & 4u)==0u)
{
_11033=_13450;
}
else
{
_11033=-_13450;
}
highp float _24275=_7619+(_10989.x*(((_19726+_13308)+_11033)-_7619));
highp uint _24497=_21258.z;
highp uint _14185=((_24497+_14535)*747796405u)+2891336453u;
highp uint _17321=((_14185 >> ((_14185 >> 28u)+4u)) ^ _14185)*277803737u;
highp float _24989=_12969-1.0;
highp uint _22611=((_17321 >> 22u) ^ _17321) >> 27u;
highp float _21435=(_22611<24u) ? _15513 : _24989;
highp float _17419=(_22611<16u) ? _24989 : _12970;
highp float _13451=(_22611<8u) ? _12970 : _17794;
highp float _19727;
if ((_22611 & 1u)==0u)
{
_19727=_21435;
}
else
{
_19727=-_21435;
}
highp float _13309;
if ((_22611 & 2u)==0u)
{
_13309=_17419;
}
else
{
_13309=-_17419;
}
highp float _11034;
if ((_22611 & 4u)==0u)
{
_11034=_13451;
}
else
{
_11034=-_13451;
}
highp float _7620=(_19727+_13309)+_11034;
highp uint _18274=_21258.w;
highp uint _14187=((_18274+_14535)*747796405u)+2891336453u;
highp uint _17322=((_14187 >> ((_14187 >> 28u)+4u)) ^ _14187)*277803737u;
highp uint _7700=((_17322 >> 22u) ^ _17322) >> 27u;
highp float _21436=(_7700<24u) ? _24988 : _24989;
highp float _17420=(_7700<16u) ? _24989 : _12970;
highp float _13452=(_7700<8u) ? _12970 : _17794;
highp float _19728;
if ((_7700 & 1u)==0u)
{
_19728=_21436;
}
else
{
_19728=-_21436;
}
highp float _13310;
if ((_7700 & 2u)==0u)
{
_13310=_17420;
}
else
{
_13310=-_17420;
}
highp float _11988;
if ((_7700 & 4u)==0u)
{
_11988=_13452;
}
else
{
_11988=-_13452;
}
highp uint _24498=_10308.x;
highp uint _14189=((_24498+_14535)*747796405u)+2891336453u;
highp uint _17323=((_14189 >> ((_14189 >> 28u)+4u)) ^ _14189)*277803737u;
highp float _24990=_12970-1.0;
highp uint _22612=((_17323 >> 22u) ^ _17323) >> 27u;
highp float _21437=(_22612<24u) ? _15513 : _12969;
highp float _17421=(_22612<16u) ? _12969 : _24990;
highp float _13453=(_22612<8u) ? _24990 : _17794;
highp float _19729;
if ((_22612 & 1u)==0u)
{
_19729=_21437;
}
else
{
_19729=-_21437;
}
highp float _13311;
if ((_22612 & 2u)==0u)
{
_13311=_17421;
}
else
{
_13311=-_17421;
}
highp float _11035;
if ((_22612 & 4u)==0u)
{
_11035=_13453;
}
else
{
_11035=-_13453;
}
highp float _7621=(_19729+_13311)+_11035;
highp uint _18275=_10308.y;
highp uint _14191=((_18275+_14535)*747796405u)+2891336453u;
highp uint _17324=((_14191 >> ((_14191 >> 28u)+4u)) ^ _14191)*277803737u;
highp uint _7701=((_17324 >> 22u) ^ _17324) >> 27u;
highp float _21438=(_7701<24u) ? _24988 : _12969;
highp float _17422=(_7701<16u) ? _12969 : _24990;
highp float _13454=(_7701<8u) ? _24990 : _17794;
highp float _19730;
if ((_7701 & 1u)==0u)
{
_19730=_21438;
}
else
{
_19730=-_21438;
}
highp float _13312;
if ((_7701 & 2u)==0u)
{
_13312=_17422;
}
else
{
_13312=-_17422;
}
highp float _11989;
if ((_7701 & 4u)==0u)
{
_11989=_13454;
}
else
{
_11989=-_13454;
}
highp float _24296=_7621+(_10989.x*(((_19730+_13312)+_11989)-_7621));
highp uint _24499=_10308.z;
highp uint _14193=((_24499+_14535)*747796405u)+2891336453u;
highp uint _17325=((_14193 >> ((_14193 >> 28u)+4u)) ^ _14193)*277803737u;
highp uint _7702=((_17325 >> 22u) ^ _17325) >> 27u;
highp float _21439=(_7702<24u) ? _15513 : _24989;
highp float _17423=(_7702<16u) ? _24989 : _24990;
highp float _13455=(_7702<8u) ? _24990 : _17794;
highp float _19731;
if ((_7702 & 1u)==0u)
{
_19731=_21439;
}
else
{
_19731=-_21439;
}
highp float _13313;
if ((_7702 & 2u)==0u)
{
_13313=_17423;
}
else
{
_13313=-_17423;
}
highp float _11036;
if ((_7702 & 4u)==0u)
{
_11036=_13455;
}
else
{
_11036=-_13455;
}
highp float _7622=(_19731+_13313)+_11036;
highp uint _18276=_10308.w;
highp uint _14195=((_18276+_14535)*747796405u)+2891336453u;
highp uint _17326=((_14195 >> ((_14195 >> 28u)+4u)) ^ _14195)*277803737u;
highp uint _7703=((_17326 >> 22u) ^ _17326) >> 27u;
highp float _21440=(_7703<24u) ? _24988 : _24989;
highp float _17424=(_7703<16u) ? _24989 : _24990;
highp float _13456=(_7703<8u) ? _24990 : _17794;
highp float _19732;
if ((_7703 & 1u)==0u)
{
_19732=_21440;
}
else
{
_19732=-_21440;
}
highp float _13314;
if ((_7703 & 2u)==0u)
{
_13314=_17424;
}
else
{
_13314=-_17424;
}
highp float _11990;
if ((_7703 & 4u)==0u)
{
_11990=_13456;
}
else
{
_11990=-_13456;
}
highp float _15704=_24275+(_10989.y*((_7620+(_10989.x*(((_19728+_13310)+_11988)-_7620)))-_24275));
highp float _15600=_15704+(_10989.z*((_24296+(_10989.y*((_7622+(_10989.x*(((_19732+_13314)+_11990)-_7622)))-_24296)))-_15704));
highp float _8875=_17794-1.0;
highp uint _14197=((_24987+_9389)*747796405u)+2891336453u;
highp uint _17327=((_14197 >> ((_14197 >> 28u)+4u)) ^ _14197)*277803737u;
highp uint _7704=((_17327 >> 22u) ^ _17327) >> 27u;
highp float _21441=(_7704<24u) ? _15513 : _12969;
highp float _17425=(_7704<16u) ? _12969 : _12970;
highp float _13457=(_7704<8u) ? _12970 : _8875;
highp float _19733;
if ((_7704 & 1u)==0u)
{
_19733=_21441;
}
else
{
_19733=-_21441;
}
highp float _13315;
if ((_7704 & 2u)==0u)
{
_13315=_17425;
}
else
{
_13315=-_17425;
}
highp float _11922;
if ((_7704 & 4u)==0u)
{
_11922=_13457;
}
else
{
_11922=-_13457;
}
highp float _18635=(_19733+_13315)+_11922;
highp uint _14199=((_18273+_9389)*747796405u)+2891336453u;
highp uint _17328=((_14199 >> ((_14199 >> 28u)+4u)) ^ _14199)*277803737u;
highp uint _7705=((_17328 >> 22u) ^ _17328) >> 27u;
highp float _21442=(_7705<24u) ? _24988 : _12969;
highp float _17426=(_7705<16u) ? _12969 : _12970;
highp float _13458=(_7705<8u) ? _12970 : _8875;
highp float _19734;
if ((_7705 & 1u)==0u)
{
_19734=_21442;
}
else
{
_19734=-_21442;
}
highp float _13316;
if ((_7705 & 2u)==0u)
{
_13316=_17426;
}
else
{
_13316=-_17426;
}
highp float _11991;
if ((_7705 & 4u)==0u)
{
_11991=_13458;
}
else
{
_11991=-_13458;
}
highp float _16201=_18635+(_10989.x*(((_19734+_13316)+_11991)-_18635));
highp uint _14201=((_24497+_9389)*747796405u)+2891336453u;
highp uint _17329=((_14201 >> ((_14201 >> 28u)+4u)) ^ _14201)*277803737u;
highp uint _7706=((_17329 >> 22u) ^ _17329) >> 27u;
highp float _21443=(_7706<24u) ? _15513 : _24989;
highp float _17427=(_7706<16u) ? _24989 : _12970;
highp float _13459=(_7706<8u) ? _12970 : _8875;
highp float _19735;
if ((_7706 & 1u)==0u)
{
_19735=_21443;
}
else
{
_19735=-_21443;
}
highp float _13317;
if ((_7706 & 2u)==0u)
{
_13317=_17427;
}
else
{
_13317=-_17427;
}
highp float _11923;
if ((_7706 & 4u)==0u)
{
_11923=_13459;
}
else
{
_11923=-_13459;
}
highp float _18636=(_19735+_13317)+_11923;
highp uint _14203=((_18274+_9389)*747796405u)+2891336453u;
highp uint _17330=((_14203 >> ((_14203 >> 28u)+4u)) ^ _14203)*277803737u;
highp uint _7707=((_17330 >> 22u) ^ _17330) >> 27u;
highp float _21444=(_7707<24u) ? _24988 : _24989;
highp float _17428=(_7707<16u) ? _24989 : _12970;
highp float _13460=(_7707<8u) ? _12970 : _8875;
highp float _19736;
if ((_7707 & 1u)==0u)
{
_19736=_21444;
}
else
{
_19736=-_21444;
}
highp float _13318;
if ((_7707 & 2u)==0u)
{
_13318=_17428;
}
else
{
_13318=-_17428;
}
highp float _11992;
if ((_7707 & 4u)==0u)
{
_11992=_13460;
}
else
{
_11992=-_13460;
}
highp uint _14205=((_24498+_9389)*747796405u)+2891336453u;
highp uint _17331=((_14205 >> ((_14205 >> 28u)+4u)) ^ _14205)*277803737u;
highp uint _7708=((_17331 >> 22u) ^ _17331) >> 27u;
highp float _21445=(_7708<24u) ? _15513 : _12969;
highp float _17429=(_7708<16u) ? _12969 : _24990;
highp float _13461=(_7708<8u) ? _24990 : _8875;
highp float _19737;
if ((_7708 & 1u)==0u)
{
_19737=_21445;
}
else
{
_19737=-_21445;
}
highp float _13319;
if ((_7708 & 2u)==0u)
{
_13319=_17429;
}
else
{
_13319=-_17429;
}
highp float _11924;
if ((_7708 & 4u)==0u)
{
_11924=_13461;
}
else
{
_11924=-_13461;
}
highp float _18637=(_19737+_13319)+_11924;
highp uint _14207=((_18275+_9389)*747796405u)+2891336453u;
highp uint _17332=((_14207 >> ((_14207 >> 28u)+4u)) ^ _14207)*277803737u;
highp uint _7709=((_17332 >> 22u) ^ _17332) >> 27u;
highp float _21446=(_7709<24u) ? _24988 : _12969;
highp float _17430=(_7709<16u) ? _12969 : _24990;
highp float _13462=(_7709<8u) ? _24990 : _8875;
highp float _19738;
if ((_7709 & 1u)==0u)
{
_19738=_21446;
}
else
{
_19738=-_21446;
}
highp float _13320;
if ((_7709 & 2u)==0u)
{
_13320=_17430;
}
else
{
_13320=-_17430;
}
highp float _11993;
if ((_7709 & 4u)==0u)
{
_11993=_13462;
}
else
{
_11993=-_13462;
}
highp float _16203=_18637+(_10989.x*(((_19738+_13320)+_11993)-_18637));
highp uint _14209=((_24499+_9389)*747796405u)+2891336453u;
highp uint _17333=((_14209 >> ((_14209 >> 28u)+4u)) ^ _14209)*277803737u;
highp uint _7710=((_17333 >> 22u) ^ _17333) >> 27u;
highp float _21447=(_7710<24u) ? _15513 : _24989;
highp float _17431=(_7710<16u) ? _24989 : _24990;
highp float _13463=(_7710<8u) ? _24990 : _8875;
highp float _19739;
if ((_7710 & 1u)==0u)
{
_19739=_21447;
}
else
{
_19739=-_21447;
}
highp float _13321;
if ((_7710 & 2u)==0u)
{
_13321=_17431;
}
else
{
_13321=-_17431;
}
highp float _11925;
if ((_7710 & 4u)==0u)
{
_11925=_13463;
}
else
{
_11925=-_13463;
}
highp float _18638=(_19739+_13321)+_11925;
highp uint _14211=((_18276+_9389)*747796405u)+2891336453u;
highp uint _17334=((_14211 >> ((_14211 >> 28u)+4u)) ^ _14211)*277803737u;
highp uint _7711=((_17334 >> 22u) ^ _17334) >> 27u;
highp float _21448=(_7711<24u) ? _24988 : _24989;
highp float _17432=(_7711<16u) ? _24989 : _24990;
highp float _13464=(_7711<8u) ? _24990 : _8875;
highp float _19740;
if ((_7711 & 1u)==0u)
{
_19740=_21448;
}
else
{
_19740=-_21448;
}
highp float _13322;
if ((_7711 & 2u)==0u)
{
_13322=_17432;
}
else
{
_13322=-_17432;
}
highp float _11994;
if ((_7711 & 4u)==0u)
{
_11994=_13464;
}
else
{
_11994=-_13464;
}
highp float _15706=_16201+(_10989.y*((_18636+(_10989.x*(((_19736+_13318)+_11992)-_18636)))-_16201));
_20117=_16308+(_17117*(_15600+((((_17794*_17794)*_17794)*((_17794*((_17794*6.0)-15.0))+1e+01))*((_15706+(_10989.z*((_16203+(_10989.y*((_18638+(_10989.x*(((_19740+_13322)+_11994)-_18638)))-_16203)))-_15706)))-_15600))));
_20196=_13139+(_17117*_17117);
_12918=_17117*_20826;
_7716=_15825*_11618;
}
highp float _19247=((pow(clamp((0.5*(_16308/sqrt(_13139)))+0.5,0.0,1.0),max(P.n7_gamma,0.01))-0.5)*(1.0+P.n7_contrast))+0.5;
highp vec2 _10679=_13196.uv0;
highp float _17335=clamp((length(_10679-vec2(0.5))*2.0)*P.n9_repetition,0.0,1.0);
float _23291=P.n9_gamma;
highp float hp_copy_23291=_23291;
highp float _10367;
if (_23291==1.0)
{
_10367=_17335;
}
else
{
_10367=pow(max(_17335,0.0),max(hp_copy_23291,0.01));
}
float _24910=P.n11_inputMin;
highp float hp_copy_24910=_24910;
float _13323=P.n11_inputMax;
highp float hp_copy_13323=_13323;
highp float _25150=hp_copy_13323-hp_copy_24910;
vec3 _10264=mix(vec4(P.n10_bg,1.0),mix(mix(vec4(vec3(mix(_19245,1.0-_19245,clamp(P.n2_invert,0.0,1.0))*P.n2_power),1.0),vec4(vec3(mix(_19246,1.0-_19246,clamp(P.n4_invert,0.0,1.0))*P.n4_power),1.0),vec4(clamp(P.n5_mix,0.0,1.0))),vec4(vec3(mix(_19247,1.0-_19247,clamp(P.n7_invert,0.0,1.0))*P.n7_power),1.0),vec4(clamp(P.n8_mix,0.0,1.0))),vec4(clamp(dot(vec4(vec3(mix(_10367,1.0-_10367,clamp(P.n9_invert,0.0,1.0))),1.0).xyz,vec3(0.2126,0.7152,0.0722)),0.0,1.0))).xyz;
highp vec3 hp_copy_10264=_10264;
vec3 _16395=vec3(_24910);
highp vec3 hp_copy_16395=_16395;
highp vec4 _13750=vec4(mix(vec3(P.n11_outputMin),vec3(P.n11_outputMax),smoothstep(vec3(0.0),vec3(1.0),(hp_copy_10264-hp_copy_16395)/vec3((abs(_25150)<1e-06) ? 1e-06 : _25150))),_4);
vec4 mp_copy_13750=_13750;
float _13465=P.n12_rotation.z;
highp float hp_copy_13465=_13465;
highp float _8403=radians(hp_copy_13465);
highp float _12249=cos(_8403);
highp float _6434=sin(_8403);
vec2 _14216=P.n12_scale.xy;
highp vec2 hp_copy_14216=_14216;
highp vec2 _24365=((mat2(vec2(_12249,-_6434),vec2(_6434,_12249))*((vec2(_10679.x,1.0-_10679.y)-vec2(0.5))-P.n12_translation.xy))/(max(abs(hp_copy_14216),vec2(1e-06))*((step(vec2(0.0),hp_copy_14216)*2.0)-vec2(1.0))))+vec2(0.5);
highp float _17336=clamp((length(vec2(_24365.x,1.0-_24365.y)-vec2(0.5))*2.0)*P.n13_repetition,0.0,1.0);
float _23292=P.n13_gamma;
highp float hp_copy_23292=_23292;
highp float _10368;
if (_23292==1.0)
{
_10368=_17336;
}
else
{
_10368=pow(max(_17336,0.0),max(hp_copy_23292,0.01));
}
vec4 _11391=vec4(clamp(dot(mix(vec4(P.n15_bg,1.0),mp_copy_13750,vec4(clamp(dot(vec4(mix(P.n14_c0,P.n14_c1,vec3(smoothstep(0.0,1.0,clamp((clamp(dot(vec4(vec3(mix(_10368,1.0-_10368,clamp(P.n13_invert,0.0,1.0))),1.0).xyz,vec3(0.2126,0.7152,0.0722)),0.0,1.0)-P.n14_p0)/max(P.n14_p1-P.n14_p0,1e-06),0.0,1.0)))),1.0).xyz,vec3(0.2126,0.7152,0.0722)),0.0,1.0))).xyz,vec3(0.2126,0.7152,0.0722)),0.0,1.0));
vec4 _22210=mix(vec4(P.n16_bg,1.0),vec4(vec3(mix(_19244,1.0-_19244,clamp(P.n0_invert,0.0,1.0))*P.n0_power),1.0),_11391);
vec3 _10984=max(mix(vec4(P.n17_bg,1.0),vec4(P.n17_fg,1.0),_11391).xyz,vec3(0.0))*P.emissiveStrength;
MaterialInputs _18063=MaterialInputs(vec4(max(_22210.xyz,vec3(0.0)),P.baseColorFactor.w*_22210.w)*vertex_color,vec4(_10984,0.0),_3,_3,_3,_2);
MaterialInputs _11392=MaterialInputs(_18063.baseColor,_18063.emissive,_3,_3,_3,_2);
vec4 _9566=_11392.baseColor;
vec4 _7974=_11392.emissive;
highp vec3 _24591=_9566.xyz+(_7974.xyz*mix(1.0,frameUniforms.x,_7974.w));
vec4 _20488=_9566;
_20488.x=_24591.x;
_20488.y=_24591.y;
_20488.z=_24591.z;
fragColor=_20488;
if (RUNTIME_CONFIG_HAS_FOG)
{
highp vec3 param=frameUniforms.rzz*(vertex_worldPosition.xyz-frameUniforms.b[3].xyz);
vec4 _17801=fog(param,sampler0_fog);
vec4 _15740=fragColor;
vec3 _8273=(_15740.xyz*(1.0-_17801.w))+_17801.xyz;
fragColor.x=_8273.x;
fragColor.y=_8273.y;
fragColor.z=_8273.z;
}
}
