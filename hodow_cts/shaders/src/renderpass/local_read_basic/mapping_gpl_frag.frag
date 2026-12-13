#version 450
layout(input_attachment_index = 0, binding = 0) uniform subpassInput inColor0;
layout(input_attachment_index = 1, binding = 1) uniform subpassInput inColor1;
layout(input_attachment_index = 2, binding = 2) uniform subpassInput inColor2;
layout(location = 3) out vec4 outColor;
void main()
{
  outColor = subpassLoad(inColor0) + subpassLoad(inColor2);
}
