#version 460
layout (location=0) in vec4 inPos;
void main(void) {
    gl_Position = inPos;
    gl_PointSize = 1.0f;
}
#version 460
layout (early_fragment_tests) in;
layout (location=0) out vec4 outColor;
void main(void) {
    gl_FragDepth = 0.25;
    outColor = vec4(0.0, 0.0, 1.0, 1.0);
}
#version 460
layout (early_fragment_tests) in;
layout (location=0) out vec4 outColor;
void main(void) {
    gl_FragDepth = 0.125;
    outColor = vec4(1.0, 0.0, 1.0, 1.0);
}
#version 460
layout (location=0) in vec4 inPos;
layout (location=0) out vec4 outColor;
void main (void) {
    gl_Position = inPos;
    outColor = vec4(1.0, float(gl_DrawID), float(gl_BaseInstance), 1.0);
}
#version 460
layout (location=0) in vec4 inColor;
layout (location=0) out vec4 outColor;
void main (void) {
    outColor = inColor;
}
#version 460

layout(location=0) in vec4 inPos;
layout(location=1) in float inRed;
layout(location=2) in float inGreen;
layout(location=3) in float inBlue;

layout(location=0) out float outRed;
layout(location=1) out float outGreen;
layout(location=2) out float outBlue;

void main(void) {
    gl_Position = inPos;
    outRed = inRed;
    outGreen = inGreen;
    outBlue = inBlue;
}
#version 460

layout(location=0) in float inRed;
layout(location=1) in float inGreen;
layout(location=2) in float inBlue;

layout(location=0) out vec4 outColor;

void main(void) {
    outColor = vec4(inRed, inGreen, inBlue, 1.0);
}
#version 460
layout (push_constant, std430) uniform PCBlock { uint seqIndex; } pc;
layout (location=0) out uvec4 outColor;
void main(void) {
    outColor = uvec4(pc.seqIndex, 0u, 255u, 255u);
}
#version 460
layout (location=0) in vec4 inPos;
void main (void) {
    gl_Position = inPos;
    gl_PointSize = 1.0;
}
#version 460
layout (location=0) out vec4 outColor;
void main (void) {
    outColor = vec4(0.0, 0.0, 1.0, 1.0);
}
#version 460
#extension GL_EXT_mesh_shader : enable
layout (local_size_x=1) in;
layout (points) out;
layout (max_vertices=1, max_primitives=1) out;
layout (set=0, binding=0, std430) readonly buffer VertBuffer0 {
    vec4 position[];
} vb0;
layout (set=0, binding=1, std430) readonly buffer VertBuffer1 {
    vec4 position[];
} vb1;
layout (push_constant, std430) uniform PushConstantBlock {
    uint firstVertex;
} pc;
uint getWorkGroupIndex (void) {
    const uint workGroupIndex = gl_NumWorkGroups.x * gl_NumWorkGroups.y * gl_WorkGroupID.z +
                                gl_NumWorkGroups.x * gl_WorkGroupID.y +
                                gl_WorkGroupID.x;
    return workGroupIndex;
}
void main(void) {
    const uint wgIndex = getWorkGroupIndex();
    const uint vertIdx = wgIndex + pc.firstVertex;
    SetMeshOutputsEXT(1, 1);
    gl_MeshVerticesEXT[0].gl_Position = vb0.position[vertIdx];
    gl_MeshVerticesEXT[0].gl_PointSize = 1.0;
    gl_PrimitivePointIndicesEXT[0] = 0;
}
#version 460
#extension GL_EXT_mesh_shader : enable
layout (local_size_x=4) in;
layout (triangles) out;
layout (max_vertices=4, max_primitives=2) out;
layout (set=0, binding=0, std430) readonly buffer VertBuffer0 {
    vec4 position[];
} vb0;
layout (set=0, binding=1, std430) readonly buffer VertBuffer1 {
    vec4 position[];
} vb1;
layout (push_constant, std430) uniform PushConstantBlock {
    uint firstVertex;
} pc;
void main(void) {
    SetMeshOutputsEXT(4, 2);
    gl_MeshVerticesEXT[gl_LocalInvocationIndex].gl_Position = vb1.position[pc.firstVertex + gl_LocalInvocationIndex];
    gl_MeshVerticesEXT[gl_LocalInvocationIndex].gl_PointSize = 1.0;
    if (gl_LocalInvocationIndex == 0u) {
        gl_PrimitiveTriangleIndicesEXT[0] = uvec3(0, 1, 2);
        gl_PrimitiveTriangleIndicesEXT[1] = uvec3(2, 1, 3);
    }
}
#version 460
layout (location=0) in vec4 inPos;
layout (location=1) in vec4 inColor;
layout (location=0) out vec4 outColor;
void main (void) {
    gl_Position = inPos;
    gl_PointSize = 1.0f;
    outColor = inColor;
}
#version 460
layout (location=0) in vec4 inColor;
layout (location=0) out vec4 outColor;
void main (void) {
    outColor = inColor.rgba;
}
#version 460
layout (location=0) in vec4 inColor;
layout (location=0) out vec4 outColor;
void main (void) {
    outColor = inColor.abgr;
}
#version 460
layout (location=0) in vec4 inPos;
layout (push_constant, std430) uniform PCBlock { vec4 offset; } pc;
void main (void)
{
    gl_Position = inPos + pc.offset;
}
#version 460
layout (location=0) out vec4 outColor;
void main (void)
{
    outColor = vec4(1.0, 0.0, 0.0, 1.0);
}
#version 460
layout (location=0) out vec4 outColor;
void main (void)
{
    outColor = vec4(1.0, 1.0, 0.0, 1.0);
}
#version 460
layout (location=0) out vec4 outColor;
void main (void)
{
    outColor = vec4(1.0, 1.0, 1.0, 1.0);
}
#version 460
layout (location=0) out vec4 outColor;
void main (void)
{
    outColor = vec4(1.0, 0.0, 1.0, 1.0);
}
#version 460
layout (location=0) in vec4 inPos;
void main (void)
{
    gl_Position = inPos;
}
#version 460
layout (location=0) out vec4 outColor;
layout (push_constant, std430) uniform PCBlock { uint seqIndex; } pc;
void main (void) {
    outColor = vec4(1.0, 1.0, float(pc.seqIndex), 1.0);
}
#version 460
layout (location=0) out vec4 outColor;
layout (push_constant, std430) uniform PCBlock { uint seqIndex; } pc;
void main (void) {
    outColor = vec4(1.0, 0.0, float(pc.seqIndex), 1.0);
}
#version 460
layout (location=0) out vec4 outColor;
layout (push_constant, std430) uniform PCBlock { uint seqIndex; } pc;
void main (void) {
    outColor = vec4(0.0, 0.0, float(pc.seqIndex), 1.0);
}
