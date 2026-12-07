#version 300 es
struct MaterialVertexInputs
{
vec2 uv0;
vec4 trideObject;
vec4 trideNormal;
vec3 worldNormal;
vec4 worldPosition;
};
struct PerRenderableData
{
mat4 worldFromModelMatrix;
mat3 worldFromModelNormalMatrix;
int morphTargetCount;
int flagsChannels;
int objectId;
float userData;
mat4 prevWorldFromWorldMatrix;
vec4 reserved[4];
};
#ifndef SPIRV_CROSS_CONSTANT_ID_1
#define SPIRV_CROSS_CONSTANT_ID_1 64
#endif
const int CONFIG_MAX_INSTANCES=SPIRV_CROSS_CONSTANT_ID_1;
#ifndef SPIRV_CROSS_CONSTANT_ID_5
#define SPIRV_CROSS_CONSTANT_ID_5 false
#endif
const bool CONFIG_POWER_VR_SHADER_WORKAROUNDS=SPIRV_CROSS_CONSTANT_ID_5;
vec3 _2;
layout(std140) uniform ObjectUniforms
{
PerRenderableData a[CONFIG_MAX_INSTANCES];
} objectUniforms;
layout(std140) uniform FrameUniforms
{
mat4 a;
mat4 b;
mat4 c;
mat4 d;
mat4 e[4];
mat4 f[4];
mat4 g;
mat3 h;
mat4 i;
vec4 j;
vec2 k;
float l;
float m;
vec4 n;
vec4 o;
vec2 p;
vec2 q;
mediump float r;
mediump float s;
mediump vec2 t;
float u;
float v;
float w;
float x;
mediump float y;
mediump float z;
mediump float az;
mediump float bz;
mediump vec4 cz;
mediump uvec3 dz;
mediump int ez;
mediump vec2 fz;
mediump int gz;
mediump int hz;
mediump int iz;
mediump int jz;
mediump float kz;
mediump float lz;
mediump vec3 mz[9];
vec3 nz;
mediump float oz;
mediump vec4 pz;
mediump vec4 qz;
vec2 rz;
mediump int sz;
mediump float tz;
vec2 uz;
mediump float vz;
mediump float wz;
vec4 xz;
mediump int yz;
mediump float zz;
vec2 azz;
mediump float bzz;
float czz;
mediump float dzz;
mediump uint ezz;
vec3 fzz;
float gzz;
mediump float hzz;
uint izz;
float jzz;
float kzz;
mediump vec3 lzz;
mediump float mzz;
float nzz;
mediump float ozz;
float pzz;
float qzz;
mat3 rzz;
vec2 szz;
vec2 tzz;
mat4 uzz;
mat4 vzz;
mediump float wzz;
mediump float xzz;
mediump float yzz;
mediump float zzz;
vec4 azzz[4];
mediump int bzzz;
mediump float czzz;
mediump float dzzz;
mediump float ezzz;
vec4 fzzz[4];
mediump vec4 gzzz[4];
mediump int hzzz;
mediump int izzz;
mediump int jzzz;
mediump int kzzz;
mat4 lzzz;
mediump vec4 mzzz[5];
} frameUniforms;
layout(location=0) in vec4 mesh_position;
layout(location=3) in vec2 mesh_uv0;
flat out int instance_index;
layout(location=1) in vec4 mesh_tangents;
out mediump vec4 vertex_worldTangent;
out vec2 vertex_uv01;
out vec4 variable_trideObject;
out vec4 variable_trideNormal;
out vec4 vertex_worldPosition;
out mediump vec3 vertex_worldNormal;
out vec4 vertex_position;
void main()
{
if (CONFIG_POWER_VR_SHADER_WORKAROUNDS)
{
instance_index=(1+gl_InstanceID)-1;
}
else
{
instance_index=gl_InstanceID;
}
MaterialVertexInputs _17546=MaterialVertexInputs(mesh_uv0,vec4(0.0),vec4(0.0),_2,(objectUniforms.a[instance_index].worldFromModelMatrix[0]*mesh_position.xyz.x)+((objectUniforms.a[instance_index].worldFromModelMatrix[1]*mesh_position.xyz.y)+((objectUniforms.a[instance_index].worldFromModelMatrix[2]*mesh_position.xyz.z)+objectUniforms.a[instance_index].worldFromModelMatrix[3])));
vec3 _12694=(vec3(1.0,0.0,0.0)+((vec3(-2.0,2.0,-2.0)*mesh_tangents.y)*mesh_tangents.yxw))+((vec3(-2.0,2.0,2.0)*mesh_tangents.z)*mesh_tangents.zwx);
vertex_worldTangent.x=_12694.x;
vertex_worldTangent.y=_12694.y;
vertex_worldTangent.z=_12694.z;
mediump vec4 _14892=vertex_worldTangent;
vec3 _9721=objectUniforms.a[instance_index].worldFromModelNormalMatrix*_14892.xyz;
vertex_worldTangent.x=_9721.x;
vertex_worldTangent.y=_9721.y;
vertex_worldTangent.z=_9721.z;
vertex_worldTangent.w=mesh_tangents.w;
MaterialVertexInputs _20268=MaterialVertexInputs(_17546.uv0,_17546.trideObject,_17546.trideNormal,objectUniforms.a[instance_index].worldFromModelNormalMatrix*((vec3(0.0,0.0,1.0)+((vec3(2.0,-2.0,-2.0)*mesh_tangents.x)*mesh_tangents.zwx))+((vec3(2.0,2.0,-2.0)*mesh_tangents.y)*mesh_tangents.wzy)),_17546.worldPosition);
vec3 _23380=_20268.worldNormal;
MaterialVertexInputs _14028=MaterialVertexInputs(_20268.uv0,vec4(mesh_position.xyz,0.0),vec4(normalize(inverse(objectUniforms.a[instance_index].worldFromModelNormalMatrix)*_23380),0.0),_23380,_20268.worldPosition);
vec4 _25161=_14028.worldPosition;
vertex_uv01=_14028.uv0;
variable_trideObject=_14028.trideObject;
variable_trideNormal=_14028.trideNormal;
vec3 _15554=_25161.xyz;
vertex_worldPosition.x=_15554.x;
vertex_worldPosition.y=_15554.y;
vertex_worldPosition.z=_15554.z;
vertex_worldNormal=_14028.worldNormal;
vec4 _8763=frameUniforms.f[0]*_25161;
vertex_position=_8763;
_8763.z=(_8763.z*frameUniforms.k.x)+(_8763.w*frameUniforms.k.y);
gl_Position=_8763;
}