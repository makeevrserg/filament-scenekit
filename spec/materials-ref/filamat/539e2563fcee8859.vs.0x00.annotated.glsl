#version 300 es
struct MaterialVertexInputs
{
vec4 color;
vec2 uv0;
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
uniform highp sampler2D materialParams_instanceTransforms;
layout(location=0) in vec4 mesh_position;
layout(location=2) in vec4 mesh_color;
layout(location=3) in vec2 mesh_uv0;
flat out int instance_index;
out mediump vec4 vertex_color;
out vec2 vertex_uv01;
out vec4 vertex_worldPosition;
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
int _8896=((objectUniforms.a[0].flagsChannels & 8192)!=0) ? instance_index : 0;
MaterialVertexInputs _17546=MaterialVertexInputs(mesh_color,mesh_uv0,(objectUniforms.a[_8896].worldFromModelMatrix[0]*mesh_position.xyz.x)+((objectUniforms.a[_8896].worldFromModelMatrix[1]*mesh_position.xyz.y)+((objectUniforms.a[_8896].worldFromModelMatrix[2]*mesh_position.xyz.z)+objectUniforms.a[_8896].worldFromModelMatrix[3])));
vec3 _12152=(mat4(vec4(texelFetch(materialParams_instanceTransforms,ivec2(0,instance_index),0)),vec4(texelFetch(materialParams_instanceTransforms,ivec2(1,instance_index),0)),vec4(texelFetch(materialParams_instanceTransforms,ivec2(2,instance_index),0)),vec4(texelFetch(materialParams_instanceTransforms,ivec2(3,instance_index),0)))*vec4(mesh_position.xyz,1.0)).xyz;
MaterialVertexInputs _17547=MaterialVertexInputs(_17546.color,_17546.uv0,(objectUniforms.a[_8896].worldFromModelMatrix[0]*_12152.x)+((objectUniforms.a[_8896].worldFromModelMatrix[1]*_12152.y)+((objectUniforms.a[_8896].worldFromModelMatrix[2]*_12152.z)+objectUniforms.a[_8896].worldFromModelMatrix[3])));
vertex_color=_17547.color;
vertex_uv01=_17547.uv0;
vertex_worldPosition.x=_17547.worldPosition.xyz.x;
vertex_worldPosition.y=_17547.worldPosition.xyz.y;
vertex_worldPosition.z=_17547.worldPosition.xyz.z;
vec4 _8763=frameUniforms.f[0]*_17547.worldPosition;
vertex_position=_8763;
_8763.z=(_8763.z*frameUniforms.k.x)+(_8763.w*frameUniforms.k.y);
gl_Position=_8763;
}