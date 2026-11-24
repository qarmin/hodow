#version 450

layout (push_constant, std430) uniform PushConstantBlock {
    vec4 color;
    uint firstVertex;
} pc;
layout (location=0) out vec4 outColor;
layout (location=0) in  vec4 inPos;

void main ()
{
    gl_Position = inPos;
    outColor    = pc.color;
}
