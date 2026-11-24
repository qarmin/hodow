#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) buffer Data { vec4 cnew, cold; } data[];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) buffer Data { vec4 cnew, cold; } data[];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
  if (gIndex != 0) data[nonuniformEXT(gIndex)].cnew = data[nonuniformEXT(rIndex)].cold;    
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) buffer Data { vec4 cnew, cold; } data[];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  FragColor = data[nonuniformEXT(rIndex)].cold;
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(rgba32f,set=0, binding = 0) uniform imageBuffer data[];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(rgba32f,set=0, binding = 0) uniform imageBuffer data[];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
  if (gIndex != 0) imageStore(data[nonuniformEXT(gIndex)], 1, imageLoad(data[nonuniformEXT(rIndex)], 0));    
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(rgba32f,set=0, binding = 0) uniform imageBuffer data[];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  FragColor = imageLoad(data[nonuniformEXT(rIndex)], 0);
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform samplerBuffer data[];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform samplerBuffer data[];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  FragColor = texelFetch(data[nonuniformEXT(rIndex)], 0);
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(r32ui,set=0, binding = 0) uniform uimage2D data[];
layout(r32ui,set=0,binding=1) uniform uimage2D idxs;
layout(constant_id=0) const int local_size_x_val = 1;                
layout(constant_id=1) const int local_size_y_val = 1;                
layout(constant_id=2) const int local_size_z_val = 1;                
layout(local_size_x_id=0,local_size_y_id=1,local_size_z_id=2) in;    
void main(void)                                                    
{                                                                    
  const int xCoord = int(gl_WorkGroupID.x * gl_WorkGroupSize.x + gl_LocalInvocationID.x);
  const int yCoord = int(gl_WorkGroupID.y);
  uvec4 c = imageLoad(idxs, ivec2(xCoord, yCoord));
  imageAtomicAdd( data[nonuniformEXT(c.r)], ivec2(0, 0), 1);
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform sampler data[];
layout(set=0,binding=1) uniform texture2D tex;
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform sampler data[];
layout(set=0,binding=1) uniform texture2D tex;
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  FragColor = texture(   nonuniformEXT(sampler2D(tex, data[rIndex])), normalpos   );
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform texture2D data[];
layout(set=0,binding=1) uniform sampler samp;
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform texture2D data[];
layout(set=0,binding=1) uniform sampler samp;
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  FragColor = texture(    nonuniformEXT(sampler2D(data[rIndex], samp)), vec2(0,0)   );
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform sampler2D data[];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform sampler2D data[];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  FragColor = texture(    data[nonuniformEXT(rIndex)], uvec2(0,0)   );
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform Data { vec4 c; } data[];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform Data { vec4 c; } data[];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  FragColor = data[nonuniformEXT(rIndex)].c;
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(input_attachment_index=1,set=0, binding = 0) uniform subpassInput data[];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  FragColor = subpassLoad(data[nonuniformEXT(rIndex)]).rgba;
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform sampler data[];
layout(set=0,binding=1) uniform texture2D tex;
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  FragColor = textureLod(nonuniformEXT(sampler2D(tex, data[rIndex])), normalpos, 1);
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform texture2D data[];
layout(set=0,binding=1) uniform sampler samp;
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  FragColor = textureLod( nonuniformEXT(sampler2D(data[rIndex], samp)), vec2(0,0), textureQueryLevels(nonuniformEXT(sampler2D(data[rIndex], samp)))-1);
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform sampler2D data[];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  FragColor = textureLod( data[nonuniformEXT(rIndex)], uvec2(0,0), textureQueryLevels(data[nonuniformEXT(rIndex)])-1);
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(set=0, binding = 0) buffer Data { vec4 cnew, cold; } data[];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(set=0, binding = 0) buffer Data { vec4 cnew, cold; } data[];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
  if (gIndex != 0) data[nonuniformEXT(gIndex)].cnew = data[nonuniformEXT(rIndex)].cold;    
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(set=0, binding = 0) buffer Data { vec4 cnew, cold; } data[];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  vec4 sumClr1 = vec4(0,0,0,0);        
  vec4 sumClr2 = vec4(0,0,0,0);        
  for (int i = pc.lowerBound; i < pc.upperBound; ++i)    
  {
    int loopIdx = texelFetch(iter, i).x;                
    sumClr1 += data[nonuniformEXT(loopIdx)].cold + data[nonuniformEXT(rIndex)].cold;    
    sumClr2 += data[nonuniformEXT(loopIdx)].cold;                        
  }
  FragColor = vec4(((sumClr1 - sumClr2) / float(pc.upperBound - pc.lowerBound)).rgb, 1);    
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(rgba32f,set=0, binding = 0) uniform imageBuffer data[];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(rgba32f,set=0, binding = 0) uniform imageBuffer data[];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
  if (gIndex != 0) imageStore(data[nonuniformEXT(gIndex)], 1, imageLoad(data[nonuniformEXT(rIndex)], 0));    
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(rgba32f,set=0, binding = 0) uniform imageBuffer data[];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  vec4 sumClr1 = vec4(0,0,0,0);        
  vec4 sumClr2 = vec4(0,0,0,0);        
  for (int i = pc.lowerBound; i < pc.upperBound; ++i)    
  {
    int loopIdx = texelFetch(iter, i).x;                
    sumClr1 += imageLoad(data[nonuniformEXT(loopIdx)], 0) + imageLoad(data[nonuniformEXT(rIndex)], 0);    
    sumClr2 += imageLoad(data[nonuniformEXT(loopIdx)], 0);                        
  }
  FragColor = vec4(((sumClr1 - sumClr2) / float(pc.upperBound - pc.lowerBound)).rgb, 1);    
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(set=0, binding = 0) uniform samplerBuffer data[];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(set=0, binding = 0) uniform samplerBuffer data[];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  vec4 sumClr1 = vec4(0,0,0,0);        
  vec4 sumClr2 = vec4(0,0,0,0);        
  for (int i = pc.lowerBound; i < pc.upperBound; ++i)    
  {
    int loopIdx = texelFetch(iter, i).x;                
    sumClr1 += texelFetch(data[nonuniformEXT(loopIdx)], 0) + texelFetch(data[nonuniformEXT(rIndex)], 0);    
    sumClr2 += texelFetch(data[nonuniformEXT(loopIdx)], 0);                        
  }
  FragColor = vec4(((sumClr1 - sumClr2) / float(pc.upperBound - pc.lowerBound)).rgb, 1);    
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(r32ui,set=0, binding = 0) uniform uimage2D data[];
layout(r32ui,set=0,binding=1) uniform uimage2D idxs;
layout(constant_id=0) const int local_size_x_val = 1;                
layout(constant_id=1) const int local_size_y_val = 1;                
layout(constant_id=2) const int local_size_z_val = 1;                
layout(local_size_x_id=0,local_size_y_id=1,local_size_z_id=2) in;    
void main(void)                                                    
{                                                                    
  const int totalAdds = pc.upperBound - pc.lowerBound;
  const int totalInvs = int(gl_WorkGroupSize.x);
  // Round number up so we never fall short in the number of additions
  const int addsPerInv = (totalAdds + totalInvs - 1) / totalInvs;
  const int baseAdd = int(gl_LocalInvocationID.x) * addsPerInv;
  for (int i = 0; i < addsPerInv; ++i) {
    const int addIdx = i + baseAdd + pc.lowerBound;
    if (addIdx < pc.upperBound) {
      imageAtomicAdd(data[nonuniformEXT(texelFetch(iter, addIdx).x)], ivec2(0, 0), 1);
    }
  }
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(set=0, binding = 0) uniform sampler data[];
layout(set=0,binding=1) uniform texture2D tex;
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(set=0, binding = 0) uniform sampler data[];
layout(set=0,binding=1) uniform texture2D tex;
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  vec4 sumClr1 = vec4(0,0,0,0);        
  vec4 sumClr2 = vec4(0,0,0,0);        
  for (int i = pc.lowerBound; i < pc.upperBound; ++i)    
  {
    int loopIdx = texelFetch(iter, i).x;                
    sumClr1 += texture(   nonuniformEXT(sampler2D(tex, data[loopIdx])), normalpos   ) + texture(   nonuniformEXT(sampler2D(tex, data[rIndex])), normalpos   );    
    sumClr2 += texture(   nonuniformEXT(sampler2D(tex, data[loopIdx])), normalpos   );                        
  }
  FragColor = vec4(((sumClr1 - sumClr2) / float(pc.upperBound - pc.lowerBound)).rgb, 1);    
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(set=0, binding = 0) uniform texture2D data[];
layout(set=0,binding=1) uniform sampler samp;
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(set=0, binding = 0) uniform texture2D data[];
layout(set=0,binding=1) uniform sampler samp;
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  vec4 sumClr1 = vec4(0,0,0,0);        
  vec4 sumClr2 = vec4(0,0,0,0);        
  for (int i = pc.lowerBound; i < pc.upperBound; ++i)    
  {
    int loopIdx = texelFetch(iter, i).x;                
    sumClr1 += texture(    nonuniformEXT(sampler2D(data[loopIdx], samp)), vec2(0,0)   ) + texture(    nonuniformEXT(sampler2D(data[rIndex], samp)), vec2(0,0)   );    
    sumClr2 += texture(    nonuniformEXT(sampler2D(data[loopIdx], samp)), vec2(0,0)   );                        
  }
  FragColor = vec4(((sumClr1 - sumClr2) / float(pc.upperBound - pc.lowerBound)).rgb, 1);    
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(set=0, binding = 0) uniform sampler2D data[];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(set=0, binding = 0) uniform sampler2D data[];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  vec4 sumClr1 = vec4(0,0,0,0);        
  vec4 sumClr2 = vec4(0,0,0,0);        
  for (int i = pc.lowerBound; i < pc.upperBound; ++i)    
  {
    int loopIdx = texelFetch(iter, i).x;                
    sumClr1 += texture(    data[nonuniformEXT(loopIdx)], uvec2(0,0)   ) + texture(    data[nonuniformEXT(rIndex)], uvec2(0,0)   );    
    sumClr2 += texture(    data[nonuniformEXT(loopIdx)], uvec2(0,0)   );                        
  }
  FragColor = vec4(((sumClr1 - sumClr2) / float(pc.upperBound - pc.lowerBound)).rgb, 1);    
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(set=0, binding = 0) uniform Data { vec4 c; } data[];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(set=0, binding = 0) uniform Data { vec4 c; } data[];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  vec4 sumClr1 = vec4(0,0,0,0);        
  vec4 sumClr2 = vec4(0,0,0,0);        
  for (int i = pc.lowerBound; i < pc.upperBound; ++i)    
  {
    int loopIdx = texelFetch(iter, i).x;                
    sumClr1 += data[nonuniformEXT(loopIdx)].c + data[nonuniformEXT(rIndex)].c;    
    sumClr2 += data[nonuniformEXT(loopIdx)].c;                        
  }
  FragColor = vec4(((sumClr1 - sumClr2) / float(pc.upperBound - pc.lowerBound)).rgb, 1);    
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(input_attachment_index=1,set=0, binding = 0) uniform subpassInput data[];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  vec4 sumClr1 = vec4(0,0,0,0);        
  vec4 sumClr2 = vec4(0,0,0,0);        
  for (int i = pc.lowerBound; i < pc.upperBound; ++i)    
  {
    int loopIdx = texelFetch(iter, i).x;                
    sumClr1 += subpassLoad(data[nonuniformEXT(loopIdx)]).rgba + subpassLoad(data[nonuniformEXT(rIndex)]).rgba;    
    sumClr2 += subpassLoad(data[nonuniformEXT(loopIdx)]).rgba;                        
  }
  FragColor = vec4(((sumClr1 - sumClr2) / float(pc.upperBound - pc.lowerBound)).rgb, 1);    
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(set=0, binding = 0) uniform sampler data[];
layout(set=0,binding=1) uniform texture2D tex;
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  vec4 sumClr1 = vec4(0,0,0,0);        
  vec4 sumClr2 = vec4(0,0,0,0);        
  for (int i = pc.lowerBound; i < pc.upperBound; ++i)    
  {
    int loopIdx = texelFetch(iter, i).x;                
    sumClr1 += textureLod(nonuniformEXT(sampler2D(tex, data[loopIdx])), normalpos, 1) + textureLod(nonuniformEXT(sampler2D(tex, data[rIndex])), normalpos, 1);    
    sumClr2 += textureLod(nonuniformEXT(sampler2D(tex, data[loopIdx])), normalpos, 1);                        
  }
  FragColor = vec4(((sumClr1 - sumClr2) / float(pc.upperBound - pc.lowerBound)).rgb, 1);    
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(set=0, binding = 0) uniform texture2D data[];
layout(set=0,binding=1) uniform sampler samp;
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  vec4 sumClr1 = vec4(0,0,0,0);        
  vec4 sumClr2 = vec4(0,0,0,0);        
  for (int i = pc.lowerBound; i < pc.upperBound; ++i)    
  {
    int loopIdx = texelFetch(iter, i).x;                
    sumClr1 += textureLod( nonuniformEXT(sampler2D(data[loopIdx], samp)), vec2(0,0), textureQueryLevels(nonuniformEXT(sampler2D(data[loopIdx], samp)))-1) + textureLod( nonuniformEXT(sampler2D(data[rIndex], samp)), vec2(0,0), textureQueryLevels(nonuniformEXT(sampler2D(data[rIndex], samp)))-1);    
    sumClr2 += textureLod( nonuniformEXT(sampler2D(data[loopIdx], samp)), vec2(0,0), textureQueryLevels(nonuniformEXT(sampler2D(data[loopIdx], samp)))-1);                        
  }
  FragColor = vec4(((sumClr1 - sumClr2) / float(pc.upperBound - pc.lowerBound)).rgb, 1);    
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(push_constant)     uniform Block { int lowerBound, upperBound; } pc;
layout(set=1,binding=2) uniform isamplerBuffer iter;    
layout(set=0, binding = 0) uniform sampler2D data[];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  vec4 sumClr1 = vec4(0,0,0,0);        
  vec4 sumClr2 = vec4(0,0,0,0);        
  for (int i = pc.lowerBound; i < pc.upperBound; ++i)    
  {
    int loopIdx = texelFetch(iter, i).x;                
    sumClr1 += textureLod( data[nonuniformEXT(loopIdx)], uvec2(0,0), textureQueryLevels(data[nonuniformEXT(loopIdx)])-1) + textureLod( data[nonuniformEXT(rIndex)], uvec2(0,0), textureQueryLevels(data[nonuniformEXT(rIndex)])-1);    
    sumClr2 += textureLod( data[nonuniformEXT(loopIdx)], uvec2(0,0), textureQueryLevels(data[nonuniformEXT(loopIdx)])-1);                        
  }
  FragColor = vec4(((sumClr1 - sumClr2) / float(pc.upperBound - pc.lowerBound)).rgb, 1);    
}                                            
               OpCapability Shader
          %1 = OpExtInstImport "GLSL.std.450"
               OpMemoryModel Logical GLSL450
               OpEntryPoint Vertex %main "main" %_ %position %in_position %normalpos %in_normalpos %vIndex %gl_VertexIndex %rIndex %index %gIndex %bIndex %aIndex %data
               OpSource GLSL 450
               OpSourceExtension "GL_EXT_nonuniform_qualifier"
               OpName %main "main"
               OpName %gl_PerVertex "gl_PerVertex"
               OpMemberName %gl_PerVertex 0 "gl_Position"
               OpMemberName %gl_PerVertex 1 "gl_PointSize"
               OpMemberName %gl_PerVertex 2 "gl_ClipDistance"
               OpMemberName %gl_PerVertex 3 "gl_CullDistance"
               OpName %_ ""
               OpName %position "position"
               OpName %in_position "in_position"
               OpName %normalpos "normalpos"
               OpName %in_normalpos "in_normalpos"
               OpName %vIndex "vIndex"
               OpName %gl_VertexIndex "gl_VertexIndex"
               OpName %rIndex "rIndex"
               OpName %index "index"
               OpName %gIndex "gIndex"
               OpName %bIndex "bIndex"
               OpName %aIndex "aIndex"
               OpName %Data "Data"
               OpMemberName %Data 0 "cnew"
               OpMemberName %Data 1 "cold"
               OpName %data "data"
               OpMemberDecorate %gl_PerVertex 0 BuiltIn Position
               OpMemberDecorate %gl_PerVertex 1 BuiltIn PointSize
               OpMemberDecorate %gl_PerVertex 2 BuiltIn ClipDistance
               OpMemberDecorate %gl_PerVertex 3 BuiltIn CullDistance
               OpDecorate %gl_PerVertex Block
               OpDecorate %position Location 0
               OpDecorate %in_position Location 0
               OpDecorate %normalpos Location 1
               OpDecorate %in_normalpos Location 1
               OpDecorate %vIndex Location 2
               OpDecorate %gl_VertexIndex BuiltIn VertexIndex
               OpDecorate %rIndex Location 3
               OpDecorate %index Location 2
               OpDecorate %gIndex Location 4
               OpDecorate %bIndex Location 5
               OpDecorate %aIndex Location 6
               OpMemberDecorate %Data 0 Offset 0
               OpMemberDecorate %Data 1 Offset 16
               OpDecorate %Data Block
               OpDecorate %data DescriptorSet 0
               OpDecorate %data Binding 0
       %void = OpTypeVoid
          %3 = OpTypeFunction %void
      %float = OpTypeFloat 32
    %v4float = OpTypeVector %float 4
       %uint = OpTypeInt 32 0
     %uint_1 = OpConstant %uint 1
%_arr_float_uint_1 = OpTypeArray %float %uint_1
%gl_PerVertex = OpTypeStruct %v4float %float %_arr_float_uint_1 %_arr_float_uint_1
%_ptr_Output_gl_PerVertex = OpTypePointer Output %gl_PerVertex
          %_ = OpVariable %_ptr_Output_gl_PerVertex Output
        %int = OpTypeInt 32 1
      %int_1 = OpConstant %int 1
%float_0_200000003 = OpConstant %float 0.200000003
%_ptr_Output_float = OpTypePointer Output %float
%_ptr_Output_v4float = OpTypePointer Output %v4float
   %position = OpVariable %_ptr_Output_v4float Output
%_ptr_Input_v4float = OpTypePointer Input %v4float
%in_position = OpVariable %_ptr_Input_v4float Input
    %v2float = OpTypeVector %float 2
%_ptr_Output_v2float = OpTypePointer Output %v2float
  %normalpos = OpVariable %_ptr_Output_v2float Output
%_ptr_Input_v2float = OpTypePointer Input %v2float
%in_normalpos = OpVariable %_ptr_Input_v2float Input
      %int_0 = OpConstant %int 0
%_ptr_Output_int = OpTypePointer Output %int
     %vIndex = OpVariable %_ptr_Output_int Output
%_ptr_Input_int = OpTypePointer Input %int
%gl_VertexIndex = OpVariable %_ptr_Input_int Input
     %rIndex = OpVariable %_ptr_Output_int Output
      %v4int = OpTypeVector %int 4
%_ptr_Input_v4int = OpTypePointer Input %v4int
      %index = OpVariable %_ptr_Input_v4int Input
     %uint_0 = OpConstant %uint 0
     %gIndex = OpVariable %_ptr_Output_int Output
     %bIndex = OpVariable %_ptr_Output_int Output
     %uint_2 = OpConstant %uint 2
     %aIndex = OpVariable %_ptr_Output_int Output
     %uint_3 = OpConstant %uint 3
       %Data = OpTypeStruct %v4float %v4float
%_arr_Data_uint_1 = OpTypeArray %Data %uint_1
%_ptr_StorageBuffer__arr_Data_uint_1 = OpTypePointer StorageBuffer %_arr_Data_uint_1
       %data = OpVariable %_ptr_StorageBuffer__arr_Data_uint_1 StorageBuffer
       %main = OpFunction %void None %3
          %5 = OpLabel
         %18 = OpAccessChain %_ptr_Output_float %_ %int_1
               OpStore %18 %float_0_200000003
         %23 = OpLoad %v4float %in_position
               OpStore %position %23
         %29 = OpLoad %v2float %in_normalpos
               OpStore %normalpos %29
         %31 = OpLoad %v4float %position
         %32 = OpAccessChain %_ptr_Output_v4float %_ %int_0
               OpStore %32 %31
         %37 = OpLoad %int %gl_VertexIndex
               OpStore %vIndex %37
         %43 = OpAccessChain %_ptr_Input_int %index %uint_0
         %44 = OpLoad %int %43
               OpStore %rIndex %44
         %46 = OpAccessChain %_ptr_Input_int %index %uint_1
         %47 = OpLoad %int %46
               OpStore %gIndex %47
         %50 = OpAccessChain %_ptr_Input_int %index %uint_2
         %51 = OpLoad %int %50
               OpStore %bIndex %51
         %54 = OpAccessChain %_ptr_Input_int %index %uint_3
         %55 = OpLoad %int %54
               OpStore %aIndex %55
               OpReturn
               OpFunctionEnd
               OpCapability Shader
               OpCapability ShaderNonUniform
               OpCapability RuntimeDescriptorArray
               OpCapability StorageBufferArrayNonUniformIndexing
               OpExtension "SPV_EXT_descriptor_indexing"
          %1 = OpExtInstImport "GLSL.std.450"
               OpMemoryModel Logical GLSL450
               OpEntryPoint Vertex %main "main" %_ %position %in_position %normalpos %in_normalpos %vIndex %gl_VertexIndex %rIndex %index %gIndex %bIndex %aIndex %data
               OpSource GLSL 450
               OpSourceExtension "GL_EXT_nonuniform_qualifier"
               OpName %main "main"
               OpName %gl_PerVertex "gl_PerVertex"
               OpMemberName %gl_PerVertex 0 "gl_Position"
               OpMemberName %gl_PerVertex 1 "gl_PointSize"
               OpMemberName %gl_PerVertex 2 "gl_ClipDistance"
               OpMemberName %gl_PerVertex 3 "gl_CullDistance"
               OpName %_ ""
               OpName %position "position"
               OpName %in_position "in_position"
               OpName %normalpos "normalpos"
               OpName %in_normalpos "in_normalpos"
               OpName %vIndex "vIndex"
               OpName %gl_VertexIndex "gl_VertexIndex"
               OpName %rIndex "rIndex"
               OpName %index "index"
               OpName %gIndex "gIndex"
               OpName %bIndex "bIndex"
               OpName %aIndex "aIndex"
               OpName %Data "Data"
               OpMemberName %Data 0 "cnew"
               OpMemberName %Data 1 "cold"
               OpName %data "data"
               OpMemberDecorate %gl_PerVertex 0 BuiltIn Position
               OpMemberDecorate %gl_PerVertex 1 BuiltIn PointSize
               OpMemberDecorate %gl_PerVertex 2 BuiltIn ClipDistance
               OpMemberDecorate %gl_PerVertex 3 BuiltIn CullDistance
               OpDecorate %gl_PerVertex Block
               OpDecorate %position Location 0
               OpDecorate %in_position Location 0
               OpDecorate %normalpos Location 1
               OpDecorate %in_normalpos Location 1
               OpDecorate %vIndex Location 2
               OpDecorate %gl_VertexIndex BuiltIn VertexIndex
               OpDecorate %rIndex Location 3
               OpDecorate %index Location 2
               OpDecorate %gIndex Location 4
               OpDecorate %bIndex Location 5
               OpDecorate %aIndex Location 6
               OpMemberDecorate %Data 0 Offset 0
               OpMemberDecorate %Data 1 Offset 16
               OpDecorate %Data Block
               OpDecorate %data DescriptorSet 0
               OpDecorate %data Binding 0
               OpDecorate %70 NonUniform
               OpDecorate %72 NonUniform
       %void = OpTypeVoid
          %3 = OpTypeFunction %void
      %float = OpTypeFloat 32
    %v4float = OpTypeVector %float 4
       %uint = OpTypeInt 32 0
     %uint_1 = OpConstant %uint 1
%_arr_float_uint_1 = OpTypeArray %float %uint_1
%gl_PerVertex = OpTypeStruct %v4float %float %_arr_float_uint_1 %_arr_float_uint_1
%_ptr_Output_gl_PerVertex = OpTypePointer Output %gl_PerVertex
          %_ = OpVariable %_ptr_Output_gl_PerVertex Output
        %int = OpTypeInt 32 1
      %int_1 = OpConstant %int 1
%float_0_200000003 = OpConstant %float 0.200000003
%_ptr_Output_float = OpTypePointer Output %float
%_ptr_Output_v4float = OpTypePointer Output %v4float
   %position = OpVariable %_ptr_Output_v4float Output
%_ptr_Input_v4float = OpTypePointer Input %v4float
%in_position = OpVariable %_ptr_Input_v4float Input
    %v2float = OpTypeVector %float 2
%_ptr_Output_v2float = OpTypePointer Output %v2float
  %normalpos = OpVariable %_ptr_Output_v2float Output
%_ptr_Input_v2float = OpTypePointer Input %v2float
%in_normalpos = OpVariable %_ptr_Input_v2float Input
      %int_0 = OpConstant %int 0
%_ptr_Output_int = OpTypePointer Output %int
     %vIndex = OpVariable %_ptr_Output_int Output
%_ptr_Input_int = OpTypePointer Input %int
%gl_VertexIndex = OpVariable %_ptr_Input_int Input
     %rIndex = OpVariable %_ptr_Output_int Output
      %v4int = OpTypeVector %int 4
%_ptr_Input_v4int = OpTypePointer Input %v4int
      %index = OpVariable %_ptr_Input_v4int Input
     %uint_0 = OpConstant %uint 0
     %gIndex = OpVariable %_ptr_Output_int Output
     %bIndex = OpVariable %_ptr_Output_int Output
     %uint_2 = OpConstant %uint 2
     %aIndex = OpVariable %_ptr_Output_int Output
     %uint_3 = OpConstant %uint 3
       %Data = OpTypeStruct %v4float %v4float
       %bool = OpTypeBool
%_runtimearr_Data = OpTypeRuntimeArray %Data
%_ptr_StorageBuffer__runtimearr_Data = OpTypePointer StorageBuffer %_runtimearr_Data
       %data = OpVariable  %_ptr_StorageBuffer__runtimearr_Data StorageBuffer
%_ptr_StorageBuffer_v4float = OpTypePointer StorageBuffer %v4float
       %main = OpFunction %void None %3
          %5 = OpLabel
         %18 = OpAccessChain %_ptr_Output_float %_ %int_1
               OpStore %18 %float_0_200000003
         %23 = OpLoad %v4float %in_position
               OpStore %position %23
         %29 = OpLoad %v2float %in_normalpos
               OpStore %normalpos %29
         %31 = OpLoad %v4float %position
         %32 = OpAccessChain %_ptr_Output_v4float %_ %int_0
               OpStore %32 %31
         %37 = OpLoad %int %gl_VertexIndex
               OpStore %vIndex %37
         %43 = OpAccessChain %_ptr_Input_int %index %uint_0
         %44 = OpLoad %int %43
               OpStore %rIndex %44
         %46 = OpAccessChain %_ptr_Input_int %index %uint_1
         %47 = OpLoad %int %46
               OpStore %gIndex %47
         %50 = OpAccessChain %_ptr_Input_int %index %uint_2
         %51 = OpLoad %int %50
               OpStore %bIndex %51
         %54 = OpAccessChain %_ptr_Input_int %index %uint_3
         %55 = OpLoad %int %54
               OpStore %aIndex %55
          %56 = OpLoad %int %gIndex
          %58 = OpINotEqual %bool %56 %int_0
                OpSelectionMerge %60 None
                OpBranchConditional %58 %59 %60
          %59 = OpLabel
          %65 = OpLoad %int %gIndex
          %66 = OpCopyObject %int %65
          %67 = OpLoad %int %rIndex
          %68 = OpCopyObject %int %67
          %70 = OpAccessChain %_ptr_StorageBuffer_v4float %data %68 %int_1
          %71 = OpLoad %v4float %70
          %72 = OpAccessChain %_ptr_StorageBuffer_v4float %data %66 %int_0
                OpStore %72 %71
                OpBranch %60
          %60 = OpLabel
               OpReturn
               OpFunctionEnd
               OpCapability Shader
               OpCapability ShaderNonUniform
               OpCapability RuntimeDescriptorArray
               OpCapability StorageBufferArrayNonUniformIndexing
               OpExtension "SPV_EXT_descriptor_indexing"
          %1 = OpExtInstImport "GLSL.std.450"
               OpMemoryModel Logical GLSL450
               OpEntryPoint Fragment %main "main" %FragColor %data %rIndex %position %normalpos %vIndex %gIndex %bIndex %aIndex
               OpExecutionMode %main OriginUpperLeft
               OpSource GLSL 450
               OpSourceExtension "GL_EXT_nonuniform_qualifier"
               OpName %main "main"
               OpName %FragColor "FragColor"
               OpName %Data "Data"
               OpMemberName %Data 0 "cnew"
               OpMemberName %Data 1 "cold"
               OpName %data "data"
               OpName %rIndex "rIndex"
               OpName %position "position"
               OpName %normalpos "normalpos"
               OpName %vIndex "vIndex"
               OpName %gIndex "gIndex"
               OpName %bIndex "bIndex"
               OpName %aIndex "aIndex"
               OpDecorate %FragColor Location 0
               OpMemberDecorate %Data 0 Offset 0
               OpMemberDecorate %Data 1 Offset 16
               OpDecorate %Data Block
               OpDecorate %data DescriptorSet 0
               OpDecorate %data Binding 0
               OpDecorate %rIndex Flat
               OpDecorate %rIndex Location 3
               OpDecorate %21 NonUniform
               OpDecorate %position Flat
               OpDecorate %position Location 0
               OpDecorate %normalpos Flat               OpDecorate %normalpos Location 1
               OpDecorate %vIndex Flat
               OpDecorate %vIndex Location 2
               OpDecorate %gIndex Flat
               OpDecorate %gIndex Location 4
               OpDecorate %bIndex Flat
               OpDecorate %bIndex Location 5
               OpDecorate %aIndex Flat
               OpDecorate %aIndex Location 6
       %void = OpTypeVoid
          %3 = OpTypeFunction %void
      %float = OpTypeFloat 32
    %v4float = OpTypeVector %float 4
%_ptr_Output_v4float = OpTypePointer Output %v4float
  %FragColor = OpVariable %_ptr_Output_v4float Output
       %Data = OpTypeStruct %v4float %v4float
%_runtimearr_Data = OpTypeRuntimeArray %Data
%_ptr_StorageBuffer__runtimearr_Data = OpTypePointer StorageBuffer %_runtimearr_Data
       %data = OpVariable %_ptr_StorageBuffer__runtimearr_Data StorageBuffer
        %int = OpTypeInt 32 1
%_ptr_Input_int = OpTypePointer Input %int
     %rIndex = OpVariable %_ptr_Input_int Input
      %int_1 = OpConstant %int 1
%_ptr_StorageBuffer_v4float = OpTypePointer StorageBuffer %v4float
%_ptr_Input_v4float = OpTypePointer Input %v4float
   %position = OpVariable %_ptr_Input_v4float Input
    %v2float = OpTypeVector %float 2
%_ptr_Input_v2float = OpTypePointer Input %v2float
  %normalpos = OpVariable %_ptr_Input_v2float Input
     %vIndex = OpVariable %_ptr_Input_int Input
     %gIndex = OpVariable %_ptr_Input_int Input
     %bIndex = OpVariable %_ptr_Input_int Input
     %aIndex = OpVariable %_ptr_Input_int Input
       %main = OpFunction %void None %3
          %5 = OpLabel
         %17 = OpLoad %int %rIndex
         %18 = OpCopyObject %int %17
         %21 = OpAccessChain %_ptr_StorageBuffer_v4float %data %18 %int_1
         %22 = OpLoad %v4float %21
               OpStore %FragColor %22
               OpReturn
               OpFunctionEnd
               OpCapability Shader
               OpCapability ImageBuffer
          %1 = OpExtInstImport "GLSL.std.450"
               OpMemoryModel Logical GLSL450
               OpEntryPoint Vertex %main "main" %_ %position %in_position %normalpos %in_normalpos %vIndex %gl_VertexIndex %rIndex %index %gIndex %bIndex %aIndex %data
               OpSource GLSL 450
               OpSourceExtension "GL_EXT_nonuniform_qualifier"
               OpName %main "main"
               OpName %gl_PerVertex "gl_PerVertex"
               OpMemberName %gl_PerVertex 0 "gl_Position"
               OpMemberName %gl_PerVertex 1 "gl_PointSize"
               OpMemberName %gl_PerVertex 2 "gl_ClipDistance"
               OpMemberName %gl_PerVertex 3 "gl_CullDistance"
               OpName %_ ""
               OpName %position "position"
               OpName %in_position "in_position"
               OpName %normalpos "normalpos"
               OpName %in_normalpos "in_normalpos"
               OpName %vIndex "vIndex"
               OpName %gl_VertexIndex "gl_VertexIndex"
               OpName %rIndex "rIndex"
               OpName %index "index"
               OpName %gIndex "gIndex"
               OpName %bIndex "bIndex"
               OpName %aIndex "aIndex"
               OpName %data "data"
               OpMemberDecorate %gl_PerVertex 0 BuiltIn Position
               OpMemberDecorate %gl_PerVertex 1 BuiltIn PointSize
               OpMemberDecorate %gl_PerVertex 2 BuiltIn ClipDistance
               OpMemberDecorate %gl_PerVertex 3 BuiltIn CullDistance
               OpDecorate %gl_PerVertex Block
               OpDecorate %position Location 0
               OpDecorate %in_position Location 0
               OpDecorate %normalpos Location 1
               OpDecorate %in_normalpos Location 1
               OpDecorate %vIndex Location 2
               OpDecorate %gl_VertexIndex BuiltIn VertexIndex
               OpDecorate %rIndex Location 3
               OpDecorate %index Location 2
               OpDecorate %gIndex Location 4
               OpDecorate %bIndex Location 5
               OpDecorate %aIndex Location 6
               OpDecorate %data DescriptorSet 0
               OpDecorate %data Binding 0
       %void = OpTypeVoid
          %3 = OpTypeFunction %void
      %float = OpTypeFloat 32
    %v4float = OpTypeVector %float 4
       %uint = OpTypeInt 32 0
     %uint_1 = OpConstant %uint 1
%_arr_float_uint_1 = OpTypeArray %float %uint_1
%gl_PerVertex = OpTypeStruct %v4float %float %_arr_float_uint_1 %_arr_float_uint_1
%_ptr_Output_gl_PerVertex = OpTypePointer Output %gl_PerVertex
          %_ = OpVariable %_ptr_Output_gl_PerVertex Output
        %int = OpTypeInt 32 1
      %int_1 = OpConstant %int 1
%float_0_200000003 = OpConstant %float 0.200000003
%_ptr_Output_float = OpTypePointer Output %float
%_ptr_Output_v4float = OpTypePointer Output %v4float
   %position = OpVariable %_ptr_Output_v4float Output
%_ptr_Input_v4float = OpTypePointer Input %v4float
%in_position = OpVariable %_ptr_Input_v4float Input
    %v2float = OpTypeVector %float 2
%_ptr_Output_v2float = OpTypePointer Output %v2float
  %normalpos = OpVariable %_ptr_Output_v2float Output
%_ptr_Input_v2float = OpTypePointer Input %v2float
%in_normalpos = OpVariable %_ptr_Input_v2float Input
      %int_0 = OpConstant %int 0
%_ptr_Output_int = OpTypePointer Output %int
     %vIndex = OpVariable %_ptr_Output_int Output
%_ptr_Input_int = OpTypePointer Input %int
%gl_VertexIndex = OpVariable %_ptr_Input_int Input
     %rIndex = OpVariable %_ptr_Output_int Output
      %v4int = OpTypeVector %int 4
%_ptr_Input_v4int = OpTypePointer Input %v4int
      %index = OpVariable %_ptr_Input_v4int Input
     %uint_0 = OpConstant %uint 0
     %gIndex = OpVariable %_ptr_Output_int Output
     %bIndex = OpVariable %_ptr_Output_int Output
     %uint_2 = OpConstant %uint 2
     %aIndex = OpVariable %_ptr_Output_int Output
     %uint_3 = OpConstant %uint 3
         %56 = OpTypeImage %float Buffer 0 0 0 2 Rgba32f
%_arr_56_uint_1 = OpTypeArray %56 %uint_1
%_ptr_UniformConstant__arr_56_uint_1 = OpTypePointer UniformConstant %_arr_56_uint_1
       %data = OpVariable %_ptr_UniformConstant__arr_56_uint_1 UniformConstant
       %main = OpFunction %void None %3
          %5 = OpLabel
         %18 = OpAccessChain %_ptr_Output_float %_ %int_1
               OpStore %18 %float_0_200000003
         %23 = OpLoad %v4float %in_position
               OpStore %position %23
         %29 = OpLoad %v2float %in_normalpos
               OpStore %normalpos %29
         %31 = OpLoad %v4float %position
         %32 = OpAccessChain %_ptr_Output_v4float %_ %int_0
               OpStore %32 %31
         %37 = OpLoad %int %gl_VertexIndex
               OpStore %vIndex %37
         %43 = OpAccessChain %_ptr_Input_int %index %uint_0
         %44 = OpLoad %int %43
               OpStore %rIndex %44
         %46 = OpAccessChain %_ptr_Input_int %index %uint_1
         %47 = OpLoad %int %46
               OpStore %gIndex %47
         %50 = OpAccessChain %_ptr_Input_int %index %uint_2
         %51 = OpLoad %int %50
               OpStore %bIndex %51
         %54 = OpAccessChain %_ptr_Input_int %index %uint_3
         %55 = OpLoad %int %54
               OpStore %aIndex %55
               OpReturn
               OpFunctionEnd
               OpCapability Shader
               OpCapability ImageBuffer
               OpCapability ShaderNonUniform
               OpCapability RuntimeDescriptorArray
               OpCapability StorageTexelBufferArrayNonUniformIndexing
               OpExtension "SPV_EXT_descriptor_indexing"
          %1 = OpExtInstImport "GLSL.std.450"
               OpMemoryModel Logical GLSL450
               OpEntryPoint Vertex %main "main" %_ %position %in_position %normalpos %in_normalpos %vIndex %gl_VertexIndex %rIndex %index %gIndex %bIndex %aIndex %data
               OpSource GLSL 450
               OpSourceExtension "GL_EXT_nonuniform_qualifier"
               OpName %main "main"
               OpName %gl_PerVertex "gl_PerVertex"
               OpMemberName %gl_PerVertex 0 "gl_Position"
               OpMemberName %gl_PerVertex 1 "gl_PointSize"
               OpMemberName %gl_PerVertex 2 "gl_ClipDistance"
               OpMemberName %gl_PerVertex 3 "gl_CullDistance"
               OpName %_ ""
               OpName %position "position"
               OpName %in_position "in_position"
               OpName %normalpos "normalpos"
               OpName %in_normalpos "in_normalpos"
               OpName %vIndex "vIndex"
               OpName %gl_VertexIndex "gl_VertexIndex"
               OpName %rIndex "rIndex"
               OpName %index "index"
               OpName %gIndex "gIndex"
               OpName %bIndex "bIndex"
               OpName %aIndex "aIndex"
               OpName %data "data"
               OpMemberDecorate %gl_PerVertex 0 BuiltIn Position
               OpMemberDecorate %gl_PerVertex 1 BuiltIn PointSize
               OpMemberDecorate %gl_PerVertex 2 BuiltIn ClipDistance
               OpMemberDecorate %gl_PerVertex 3 BuiltIn CullDistance
               OpDecorate %gl_PerVertex Block
               OpDecorate %position Location 0
               OpDecorate %in_position Location 0
               OpDecorate %normalpos Location 1
               OpDecorate %in_normalpos Location 1
               OpDecorate %vIndex Location 2
               OpDecorate %gl_VertexIndex BuiltIn VertexIndex
               OpDecorate %rIndex Location 3
               OpDecorate %index Location 2
               OpDecorate %gIndex Location 4
               OpDecorate %bIndex Location 5
               OpDecorate %aIndex Location 6
               OpDecorate %data DescriptorSet 0
               OpDecorate %data Binding 0
               OpDecorate %69 NonUniform
               OpDecorate %73 NonUniform
       %void = OpTypeVoid
          %3 = OpTypeFunction %void
      %float = OpTypeFloat 32
    %v4float = OpTypeVector %float 4
       %uint = OpTypeInt 32 0
     %uint_1 = OpConstant %uint 1
%_arr_float_uint_1 = OpTypeArray %float %uint_1
%gl_PerVertex = OpTypeStruct %v4float %float %_arr_float_uint_1 %_arr_float_uint_1
%_ptr_Output_gl_PerVertex = OpTypePointer Output %gl_PerVertex
          %_ = OpVariable %_ptr_Output_gl_PerVertex Output
        %int = OpTypeInt 32 1
      %int_1 = OpConstant %int 1
%float_0_200000003 = OpConstant %float 0.200000003
%_ptr_Output_float = OpTypePointer Output %float
%_ptr_Output_v4float = OpTypePointer Output %v4float
   %position = OpVariable %_ptr_Output_v4float Output
%_ptr_Input_v4float = OpTypePointer Input %v4float
%in_position = OpVariable %_ptr_Input_v4float Input
    %v2float = OpTypeVector %float 2
%_ptr_Output_v2float = OpTypePointer Output %v2float
  %normalpos = OpVariable %_ptr_Output_v2float Output
%_ptr_Input_v2float = OpTypePointer Input %v2float
%in_normalpos = OpVariable %_ptr_Input_v2float Input
      %int_0 = OpConstant %int 0
%_ptr_Output_int = OpTypePointer Output %int
     %vIndex = OpVariable %_ptr_Output_int Output
%_ptr_Input_int = OpTypePointer Input %int
%gl_VertexIndex = OpVariable %_ptr_Input_int Input
     %rIndex = OpVariable %_ptr_Output_int Output
      %v4int = OpTypeVector %int 4
%_ptr_Input_v4int = OpTypePointer Input %v4int
      %index = OpVariable %_ptr_Input_v4int Input
     %uint_0 = OpConstant %uint 0
     %gIndex = OpVariable %_ptr_Output_int Output
     %bIndex = OpVariable %_ptr_Output_int Output
     %uint_2 = OpConstant %uint 2
     %aIndex = OpVariable %_ptr_Output_int Output
     %uint_3 = OpConstant %uint 3
        %bool = OpTypeBool
          %61 = OpTypeImage %float Buffer 0 0 0 2 Rgba32f
 %_runtimearr_61 = OpTypeRuntimeArray %61
 %_ptr_UniformConstant__runtimearr_61 = OpTypePointer UniformConstant %_runtimearr_61
        %data = OpVariable %_ptr_UniformConstant__runtimearr_61 UniformConstant
 %_ptr_UniformConstant_61 = OpTypePointer UniformConstant %61
       %main = OpFunction %void None %3
          %5 = OpLabel
         %18 = OpAccessChain %_ptr_Output_float %_ %int_1
               OpStore %18 %float_0_200000003
         %23 = OpLoad %v4float %in_position
               OpStore %position %23
         %29 = OpLoad %v2float %in_normalpos
               OpStore %normalpos %29
         %31 = OpLoad %v4float %position
         %32 = OpAccessChain %_ptr_Output_v4float %_ %int_0
               OpStore %32 %31
         %37 = OpLoad %int %gl_VertexIndex
               OpStore %vIndex %37
         %43 = OpAccessChain %_ptr_Input_int %index %uint_0
         %44 = OpLoad %int %43
               OpStore %rIndex %44
         %46 = OpAccessChain %_ptr_Input_int %index %uint_1
         %47 = OpLoad %int %46
               OpStore %gIndex %47
         %50 = OpAccessChain %_ptr_Input_int %index %uint_2
         %51 = OpLoad %int %50
               OpStore %bIndex %51
         %54 = OpAccessChain %_ptr_Input_int %index %uint_3
         %55 = OpLoad %int %54
               OpStore %aIndex %55
          %56 = OpLoad %int %gIndex
          %58 = OpINotEqual %bool %56 %int_0
                OpSelectionMerge %60 None
                OpBranchConditional %58 %59 %60
          %59 = OpLabel
          %65 = OpLoad %int %gIndex
          %66 = OpCopyObject %int %65
          %68 = OpAccessChain %_ptr_UniformConstant_61 %data %66
          %69 = OpLoad %61 %68
          %70 = OpLoad %int %rIndex
          %71 = OpCopyObject %int %70
          %72 = OpAccessChain %_ptr_UniformConstant_61 %data %71
          %73 = OpLoad %61 %72
          %74 = OpImageRead %v4float %73 %int_0
                OpImageWrite %69 %int_1 %74
                OpBranch %60
          %60 = OpLabel
               OpReturn
               OpFunctionEnd
               OpCapability Shader
               OpCapability ImageBuffer
               OpCapability ShaderNonUniform
               OpCapability RuntimeDescriptorArray
               OpCapability StorageTexelBufferArrayNonUniformIndexing
               OpExtension "SPV_EXT_descriptor_indexing"
          %1 = OpExtInstImport "GLSL.std.450"
               OpMemoryModel Logical GLSL450
               OpEntryPoint Fragment %main "main" %FragColor %data %rIndex %position %normalpos %vIndex %gIndex %bIndex %aIndex
               OpExecutionMode %main OriginUpperLeft
               OpSource GLSL 450
               OpSourceExtension "GL_EXT_nonuniform_qualifier"
               OpName %main "main"
               OpName %FragColor "FragColor"
               OpName %data "data"
               OpName %rIndex "rIndex"
               OpName %position "position"
               OpName %normalpos "normalpos"
               OpName %vIndex "vIndex"
               OpName %gIndex "gIndex"
               OpName %bIndex "bIndex"
               OpName %aIndex "aIndex"
               OpDecorate %FragColor Location 0
               OpDecorate %data DescriptorSet 0
               OpDecorate %data Binding 0
               OpDecorate %rIndex Flat
               OpDecorate %rIndex Location 3
               OpDecorate %21 NonUniform
               OpDecorate %position Flat
               OpDecorate %position Location 0
               OpDecorate %normalpos Flat
               OpDecorate %normalpos Location 1
               OpDecorate %vIndex Flat
               OpDecorate %vIndex Location 2
               OpDecorate %gIndex Flat
               OpDecorate %gIndex Location 4
               OpDecorate %bIndex Flat
               OpDecorate %bIndex Location 5
               OpDecorate %aIndex Flat
               OpDecorate %aIndex Location 6
       %void = OpTypeVoid
          %3 = OpTypeFunction %void
      %float = OpTypeFloat 32
    %v4float = OpTypeVector %float 4
%_ptr_Output_v4float = OpTypePointer Output %v4float
  %FragColor = OpVariable %_ptr_Output_v4float Output
         %10 = OpTypeImage %float Buffer 0 0 0 2 Rgba32f
%_runtimearr_10 = OpTypeRuntimeArray %10
%_ptr_UniformConstant__runtimearr_10 = OpTypePointer UniformConstant %_runtimearr_10
       %data = OpVariable %_ptr_UniformConstant__runtimearr_10 UniformConstant
        %int = OpTypeInt 32 1
%_ptr_Input_int = OpTypePointer Input %int
     %rIndex = OpVariable %_ptr_Input_int Input
%_ptr_UniformConstant_10 = OpTypePointer UniformConstant %10
      %int_0 = OpConstant %int 0
%_ptr_Input_v4float = OpTypePointer Input %v4float
   %position = OpVariable %_ptr_Input_v4float Input
    %v2float = OpTypeVector %float 2
%_ptr_Input_v2float = OpTypePointer Input %v2float
  %normalpos = OpVariable %_ptr_Input_v2float Input
     %vIndex = OpVariable %_ptr_Input_int Input
     %gIndex = OpVariable %_ptr_Input_int Input
     %bIndex = OpVariable %_ptr_Input_int Input
     %aIndex = OpVariable %_ptr_Input_int Input
       %main = OpFunction %void None %3
          %5 = OpLabel
         %17 = OpLoad %int %rIndex
         %18 = OpCopyObject %int %17
         %20 = OpAccessChain %_ptr_UniformConstant_10 %data %18
         %21 = OpLoad %10 %20
         %23 = OpImageRead %v4float %21 %int_0
               OpStore %FragColor %23
               OpReturn
               OpFunctionEnd
               OpCapability Shader
               OpCapability SampledBuffer
          %1 = OpExtInstImport "GLSL.std.450"
               OpMemoryModel Logical GLSL450
               OpEntryPoint Vertex %main "main" %_ %position %in_position %normalpos %in_normalpos %vIndex %gl_VertexIndex %rIndex %index %gIndex %bIndex %aIndex
               OpSource GLSL 450
               OpSourceExtension "GL_EXT_nonuniform_qualifier"
               OpSourceExtension "GL_EXT_texture_buffer"
               OpName %main "main"
               OpName %gl_PerVertex "gl_PerVertex"
               OpMemberName %gl_PerVertex 0 "gl_Position"
               OpMemberName %gl_PerVertex 1 "gl_PointSize"
               OpMemberName %gl_PerVertex 2 "gl_ClipDistance"
               OpMemberName %gl_PerVertex 3 "gl_CullDistance"
               OpName %_ ""
               OpName %position "position"
               OpName %in_position "in_position"
               OpName %normalpos "normalpos"
               OpName %in_normalpos "in_normalpos"
               OpName %vIndex "vIndex"
               OpName %gl_VertexIndex "gl_VertexIndex"
               OpName %rIndex "rIndex"
               OpName %index "index"
               OpName %gIndex "gIndex"
               OpName %bIndex "bIndex"
               OpName %aIndex "aIndex"
               OpMemberDecorate %gl_PerVertex 0 BuiltIn Position
               OpMemberDecorate %gl_PerVertex 1 BuiltIn PointSize
               OpMemberDecorate %gl_PerVertex 2 BuiltIn ClipDistance
               OpMemberDecorate %gl_PerVertex 3 BuiltIn CullDistance
               OpDecorate %gl_PerVertex Block
               OpDecorate %position Location 0
               OpDecorate %in_position Location 0
               OpDecorate %normalpos Location 1
               OpDecorate %in_normalpos Location 1
               OpDecorate %vIndex Location 2
               OpDecorate %gl_VertexIndex BuiltIn VertexIndex
               OpDecorate %rIndex Location 3
               OpDecorate %index Location 2
               OpDecorate %gIndex Location 4
               OpDecorate %bIndex Location 5
               OpDecorate %aIndex Location 6
       %void = OpTypeVoid
          %3 = OpTypeFunction %void
      %float = OpTypeFloat 32
    %v4float = OpTypeVector %float 4
       %uint = OpTypeInt 32 0
     %uint_1 = OpConstant %uint 1
%_arr_float_uint_1 = OpTypeArray %float %uint_1
%gl_PerVertex = OpTypeStruct %v4float %float %_arr_float_uint_1 %_arr_float_uint_1
%_ptr_Output_gl_PerVertex = OpTypePointer Output %gl_PerVertex
          %_ = OpVariable %_ptr_Output_gl_PerVertex Output
        %int = OpTypeInt 32 1
      %int_1 = OpConstant %int 1
%float_0_200000003 = OpConstant %float 0.200000003
%_ptr_Output_float = OpTypePointer Output %float
%_ptr_Output_v4float = OpTypePointer Output %v4float
   %position = OpVariable %_ptr_Output_v4float Output
%_ptr_Input_v4float = OpTypePointer Input %v4float
%in_position = OpVariable %_ptr_Input_v4float Input
    %v2float = OpTypeVector %float 2
%_ptr_Output_v2float = OpTypePointer Output %v2float
  %normalpos = OpVariable %_ptr_Output_v2float Output
%_ptr_Input_v2float = OpTypePointer Input %v2float
%in_normalpos = OpVariable %_ptr_Input_v2float Input
      %int_0 = OpConstant %int 0
%_ptr_Output_int = OpTypePointer Output %int
     %vIndex = OpVariable %_ptr_Output_int Output
%_ptr_Input_int = OpTypePointer Input %int
%gl_VertexIndex = OpVariable %_ptr_Input_int Input
     %rIndex = OpVariable %_ptr_Output_int Output
      %v4int = OpTypeVector %int 4
%_ptr_Input_v4int = OpTypePointer Input %v4int
      %index = OpVariable %_ptr_Input_v4int Input
     %uint_0 = OpConstant %uint 0
     %gIndex = OpVariable %_ptr_Output_int Output
     %bIndex = OpVariable %_ptr_Output_int Output
     %uint_2 = OpConstant %uint 2
     %aIndex = OpVariable %_ptr_Output_int Output
     %uint_3 = OpConstant %uint 3
       %main = OpFunction %void None %3
          %5 = OpLabel
         %18 = OpAccessChain %_ptr_Output_float %_ %int_1
               OpStore %18 %float_0_200000003
         %23 = OpLoad %v4float %in_position
               OpStore %position %23
         %29 = OpLoad %v2float %in_normalpos
               OpStore %normalpos %29
         %31 = OpLoad %v4float %position
         %32 = OpAccessChain %_ptr_Output_v4float %_ %int_0
               OpStore %32 %31
         %37 = OpLoad %int %gl_VertexIndex
               OpStore %vIndex %37
         %43 = OpAccessChain %_ptr_Input_int %index %uint_0
         %44 = OpLoad %int %43
               OpStore %rIndex %44
         %46 = OpAccessChain %_ptr_Input_int %index %uint_1
         %47 = OpLoad %int %46
               OpStore %gIndex %47
         %50 = OpAccessChain %_ptr_Input_int %index %uint_2
         %51 = OpLoad %int %50
               OpStore %bIndex %51
         %54 = OpAccessChain %_ptr_Input_int %index %uint_3
         %55 = OpLoad %int %54
               OpStore %aIndex %55
               OpReturn
               OpFunctionEnd
               OpCapability Shader
               OpCapability SampledBuffer
               OpCapability ShaderNonUniform
               OpCapability RuntimeDescriptorArray
               OpCapability UniformTexelBufferArrayNonUniformIndexing
               OpExtension "SPV_EXT_descriptor_indexing"
          %1 = OpExtInstImport "GLSL.std.450"
               OpMemoryModel Logical GLSL450
               OpEntryPoint Fragment %main "main" %FragColor %data %rIndex %position %normalpos %vIndex %gIndex %bIndex %aIndex
               OpExecutionMode %main OriginUpperLeft
               OpSource GLSL 450
               OpSourceExtension "GL_EXT_nonuniform_qualifier"
               OpSourceExtension "GL_EXT_texture_buffer"
               OpName %main "main"
               OpName %FragColor "FragColor"
               OpName %data "data"
               OpName %rIndex "rIndex"
               OpName %position "position"
               OpName %normalpos "normalpos"
               OpName %vIndex "vIndex"
               OpName %gIndex "gIndex"
               OpName %bIndex "bIndex"
               OpName %aIndex "aIndex"
               OpDecorate %FragColor Location 0
               OpDecorate %data DescriptorSet 0
               OpDecorate %data Binding 0
               OpDecorate %rIndex Flat
               OpDecorate %rIndex Location 3
               OpDecorate %24 NonUniform
               OpDecorate %position Flat
               OpDecorate %position Location 0
               OpDecorate %normalpos Flat
               OpDecorate %normalpos Location 1
               OpDecorate %vIndex Flat
               OpDecorate %vIndex Location 2
               OpDecorate %gIndex Flat
               OpDecorate %gIndex Location 4
               OpDecorate %bIndex Flat
               OpDecorate %bIndex Location 5
               OpDecorate %aIndex Flat
               OpDecorate %aIndex Location 6
       %void = OpTypeVoid
          %3 = OpTypeFunction %void
      %float = OpTypeFloat 32
    %v4float = OpTypeVector %float 4
%_ptr_Output_v4float = OpTypePointer Output %v4float
  %FragColor = OpVariable %_ptr_Output_v4float Output
         %10 = OpTypeImage %float Buffer 0 0 0 1 Unknown
         %11 = OpTypeSampledImage %10
%_runtimearr_11 = OpTypeRuntimeArray %11
%_ptr_UniformConstant__runtimearr_11 = OpTypePointer UniformConstant %_runtimearr_11
       %data = OpVariable %_ptr_UniformConstant__runtimearr_11 UniformConstant
        %int = OpTypeInt 32 1
%_ptr_Input_int = OpTypePointer Input %int
     %rIndex = OpVariable %_ptr_Input_int Input
%_ptr_UniformConstant_11 = OpTypePointer UniformConstant %11
      %int_0 = OpConstant %int 0
%_ptr_Input_v4float = OpTypePointer Input %v4float
   %position = OpVariable %_ptr_Input_v4float Input
    %v2float = OpTypeVector %float 2
%_ptr_Input_v2float = OpTypePointer Input %v2float
  %normalpos = OpVariable %_ptr_Input_v2float Input
     %vIndex = OpVariable %_ptr_Input_int Input
     %gIndex = OpVariable %_ptr_Input_int Input
     %bIndex = OpVariable %_ptr_Input_int Input
     %aIndex = OpVariable %_ptr_Input_int Input
       %main = OpFunction %void None %3
          %5 = OpLabel
         %18 = OpLoad %int %rIndex
         %19 = OpCopyObject %int %18
         %21 = OpAccessChain %_ptr_UniformConstant_11 %data %19
         %22 = OpLoad %11 %21
         %24 = OpImage %10 %22
         %25 = OpImageFetch %v4float %24 %int_0
               OpStore %FragColor %25
               OpReturn
               OpFunctionEnd
               OpCapability Shader
               OpCapability ShaderNonUniform
               OpCapability RuntimeDescriptorArray
               OpCapability UniformBufferArrayNonUniformIndexing
               OpExtension "SPV_EXT_descriptor_indexing"
          %1 = OpExtInstImport "GLSL.std.450"
               OpMemoryModel Logical GLSL450
               OpEntryPoint Fragment %main "main" %FragColor %data %rIndex %position %normalpos %vIndex %gIndex %bIndex %aIndex
               OpExecutionMode %main OriginUpperLeft
               OpSource GLSL 450
               OpSourceExtension "GL_EXT_nonuniform_qualifier"
               OpName %main "main"
               OpName %FragColor "FragColor"
               OpName %Data "Data"
               OpMemberName %Data 0 "c"
               OpName %data "data"
               OpName %rIndex "rIndex"
               OpName %position "position"
               OpName %normalpos "normalpos"
               OpName %vIndex "vIndex"
               OpName %gIndex "gIndex"
               OpName %bIndex "bIndex"
               OpName %aIndex "aIndex"
               OpDecorate %FragColor Location 0
               OpMemberDecorate %Data 0 Offset 0
               OpDecorate %Data Block
               OpDecorate %data DescriptorSet 0
               OpDecorate %data Binding 0
               OpDecorate %rIndex Flat
               OpDecorate %rIndex Location 3
               OpDecorate %21 NonUniform
               OpDecorate %position Flat
               OpDecorate %position Location 0
               OpDecorate %normalpos Flat
               OpDecorate %normalpos Location 1
               OpDecorate %vIndex Flat
               OpDecorate %vIndex Location 2
               OpDecorate %gIndex Flat
               OpDecorate %gIndex Location 4
               OpDecorate %bIndex Flat
               OpDecorate %bIndex Location 5
               OpDecorate %aIndex Flat
               OpDecorate %aIndex Location 6
       %void = OpTypeVoid
          %3 = OpTypeFunction %void
      %float = OpTypeFloat 32
    %v4float = OpTypeVector %float 4
%_ptr_Output_v4float = OpTypePointer Output %v4float
  %FragColor = OpVariable %_ptr_Output_v4float Output
       %Data = OpTypeStruct %v4float
%_runtimearr_Data = OpTypeRuntimeArray %Data
%_ptr_Uniform__runtimearr_Data = OpTypePointer Uniform %_runtimearr_Data
       %data = OpVariable %_ptr_Uniform__runtimearr_Data Uniform
        %int = OpTypeInt 32 1
%_ptr_Input_int = OpTypePointer Input %int
     %rIndex = OpVariable %_ptr_Input_int Input
      %int_0 = OpConstant %int 0
%_ptr_Uniform_v4float = OpTypePointer Uniform %v4float
%_ptr_Input_v4float = OpTypePointer Input %v4float
   %position = OpVariable %_ptr_Input_v4float Input
    %v2float = OpTypeVector %float 2
%_ptr_Input_v2float = OpTypePointer Input %v2float
  %normalpos = OpVariable %_ptr_Input_v2float Input
     %vIndex = OpVariable %_ptr_Input_int Input
     %gIndex = OpVariable %_ptr_Input_int Input
     %bIndex = OpVariable %_ptr_Input_int Input
     %aIndex = OpVariable %_ptr_Input_int Input
       %main = OpFunction %void None %3
          %5 = OpLabel
         %17 = OpLoad %int %rIndex
         %18 = OpCopyObject %int %17
         %21 = OpAccessChain %_ptr_Uniform_v4float %data %18 %int_0
         %22 = OpLoad %v4float %21
               OpStore %FragColor %22
               OpReturn
               OpFunctionEnd
               OpCapability Shader
               OpCapability ShaderNonUniform
               OpCapability RuntimeDescriptorArray
               OpCapability SampledImageArrayNonUniformIndexing
               OpExtension "SPV_EXT_descriptor_indexing"
          %1 = OpExtInstImport "GLSL.std.450"
               OpMemoryModel Logical GLSL450
               OpEntryPoint Fragment %main "main" %FragColor %data %rIndex %position %normalpos %vIndex %gIndex %bIndex %aIndex
               OpExecutionMode %main OriginUpperLeft
               OpSource GLSL 450
               OpSourceExtension "GL_EXT_nonuniform_qualifier"
               OpSourceExtension "GL_EXT_texture_buffer"
               OpName %main "main"
               OpName %FragColor "FragColor"
               OpName %data "data"
               OpName %rIndex "rIndex"
               OpName %position "position"
               OpName %normalpos "normalpos"
               OpName %vIndex "vIndex"
               OpName %gIndex "gIndex"
               OpName %bIndex "bIndex"
               OpName %aIndex "aIndex"
               OpDecorate %FragColor Location 0
               OpDecorate %data DescriptorSet 0
               OpDecorate %data Binding 0
               OpDecorate %rIndex Flat
               OpDecorate %rIndex Location 3
               OpDecorate %22 NonUniform
               OpDecorate %position Flat
               OpDecorate %position Location 0
               OpDecorate %normalpos Flat
               OpDecorate %normalpos Location 1
               OpDecorate %vIndex Flat
               OpDecorate %vIndex Location 2
               OpDecorate %gIndex Flat
               OpDecorate %gIndex Location 4
               OpDecorate %bIndex Flat
               OpDecorate %bIndex Location 5
               OpDecorate %aIndex Flat
               OpDecorate %aIndex Location 6
       %void = OpTypeVoid
          %3 = OpTypeFunction %void
      %float = OpTypeFloat 32
    %v4float = OpTypeVector %float 4
%_ptr_Output_v4float = OpTypePointer Output %v4float
  %FragColor = OpVariable %_ptr_Output_v4float Output
         %10 = OpTypeImage %float 2D 0 0 0 1 Unknown
         %11 = OpTypeSampledImage %10
%_runtimearr_11 = OpTypeRuntimeArray %11
%_ptr_UniformConstant__runtimearr_11 = OpTypePointer UniformConstant %_runtimearr_11
       %data = OpVariable %_ptr_UniformConstant__runtimearr_11 UniformConstant
        %int = OpTypeInt 32 1
%_ptr_Input_int = OpTypePointer Input %int
     %rIndex = OpVariable %_ptr_Input_int Input
%_ptr_UniformConstant_11 = OpTypePointer UniformConstant %11
    %v2float = OpTypeVector %float 2
    %float_0 = OpConstant %float 0
      %int_1 = OpConstant %int 1
         %25 = OpConstantComposite %v2float %float_0 %float_0
%_ptr_Input_v4float = OpTypePointer Input %v4float
   %position = OpVariable %_ptr_Input_v4float Input
%_ptr_Input_v2float = OpTypePointer Input %v2float
  %normalpos = OpVariable %_ptr_Input_v2float Input
     %vIndex = OpVariable %_ptr_Input_int Input
     %gIndex = OpVariable %_ptr_Input_int Input
     %bIndex = OpVariable %_ptr_Input_int Input
     %aIndex = OpVariable %_ptr_Input_int Input
       %main = OpFunction %void None %3
          %5 = OpLabel
         %18 = OpLoad %int %rIndex
         %19 = OpCopyObject %int %18
         %21 = OpAccessChain %_ptr_UniformConstant_11 %data %19
         %22 = OpLoad %11 %21
         %26 = OpImageSampleImplicitLod %v4float %22 %25
               OpStore %FragColor %26
               OpReturn
               OpFunctionEnd
               OpCapability Shader
               OpCapability ShaderNonUniform
               OpCapability RuntimeDescriptorArray
               OpCapability StorageImageArrayNonUniformIndexing
               OpExtension "SPV_EXT_descriptor_indexing"
          %1 = OpExtInstImport "GLSL.std.450"
               OpMemoryModel Logical GLSL450
               OpEntryPoint GLCompute %main "main" %idxs %gl_WorkGroupID %data
               OpExecutionMode %main LocalSize 1 1 1
               OpSource GLSL 450
               OpSourceExtension "GL_EXT_nonuniform_qualifier"
               OpName %main "main"
               OpName %c "c"
               OpName %idxs "idxs"
               OpName %gl_WorkGroupID "gl_WorkGroupID"
               OpName %data "data"
               OpDecorate %idxs DescriptorSet 0
               OpDecorate %idxs Binding 1
               OpDecorate %gl_WorkGroupID BuiltIn WorkgroupId
               OpDecorate %data DescriptorSet 0
               OpDecorate %data Binding 0
               OpDecorate %41 NonUniform
               OpDecorate %gl_WorkGroupSize BuiltIn WorkgroupSize
       %void = OpTypeVoid
          %3 = OpTypeFunction %void
       %uint = OpTypeInt 32 0
     %v4uint = OpTypeVector %uint 4
%_ptr_Function_v4uint = OpTypePointer Function %v4uint
         %10 = OpTypeImage %uint 2D 0 0 0 2 R32ui
%_ptr_UniformConstant_10 = OpTypePointer UniformConstant %10
       %idxs = OpVariable %_ptr_UniformConstant_10 UniformConstant
     %v3uint = OpTypeVector %uint 3
%_ptr_Input_v3uint = OpTypePointer Input %v3uint
%gl_WorkGroupID = OpVariable %_ptr_Input_v3uint Input
     %uint_0 = OpConstant %uint 0
%_ptr_Input_uint = OpTypePointer Input %uint
        %int = OpTypeInt 32 1
     %uint_1 = OpConstant %uint 1
      %v2int = OpTypeVector %int 2
%_runtimearr_10 = OpTypeRuntimeArray %10
%_ptr_UniformConstant__runtimearr_10 = OpTypePointer UniformConstant %_runtimearr_10
       %data = OpVariable %_ptr_UniformConstant__runtimearr_10 UniformConstant
%_ptr_Function_uint = OpTypePointer Function %uint
      %int_0 = OpConstant %int 0
         %39 = OpConstantComposite %v2int %int_0 %int_0
%_ptr_Image_uint = OpTypePointer Image %uint
%gl_WorkGroupSize = OpConstantComposite %v3uint %uint_1 %uint_1 %uint_1
       %main = OpFunction %void None %3
          %5 = OpLabel
          %c = OpVariable %_ptr_Function_v4uint Function
         %13 = OpLoad %10 %idxs
         %19 = OpAccessChain %_ptr_Input_uint %gl_WorkGroupID %uint_0
         %20 = OpLoad %uint %19
         %22 = OpBitcast %int %20
         %24 = OpAccessChain %_ptr_Input_uint %gl_WorkGroupID %uint_1
         %25 = OpLoad %uint %24
         %26 = OpBitcast %int %25
         %28 = OpCompositeConstruct %v2int %22 %26
         %29 = OpImageRead %v4uint %13 %28 ZeroExtend
               OpStore %c %29
         %34 = OpAccessChain %_ptr_Function_uint %c %uint_0
         %35 = OpLoad %uint %34
         %36 = OpCopyObject %uint %35
         %37 = OpAccessChain %_ptr_UniformConstant_10 %data %36
         %41 = OpImageTexelPointer %_ptr_Image_uint %37 %39 %uint_0
         %42 = OpAtomicIAdd %uint %41 %uint_1 %uint_0 %uint_1
               OpReturn
               OpFunctionEnd
               OpCapability Shader
               OpCapability ImageQuery
               OpCapability ShaderNonUniform
               OpCapability RuntimeDescriptorArray
               OpCapability SampledImageArrayNonUniformIndexing
               OpExtension "SPV_EXT_descriptor_indexing"
          %1 = OpExtInstImport "GLSL.std.450"
               OpMemoryModel Logical GLSL450
               OpEntryPoint Fragment %main "main" %FragColor %data %rIndex %position %normalpos %vIndex %gIndex %bIndex %aIndex
               OpExecutionMode %main OriginUpperLeft
               OpSource GLSL 450
               OpSourceExtension "GL_EXT_nonuniform_qualifier"
               OpSourceExtension "GL_EXT_texture_buffer"
               OpName %main "main"
               OpName %FragColor "FragColor"
               OpName %data "data"
               OpName %rIndex "rIndex"
               OpName %position "position"
               OpName %normalpos "normalpos"
               OpName %vIndex "vIndex"
               OpName %gIndex "gIndex"
               OpName %bIndex "bIndex"
               OpName %aIndex "aIndex"
               OpDecorate %FragColor Location 0
               OpDecorate %data DescriptorSet 0
               OpDecorate %data Binding 0
               OpDecorate %rIndex Flat
               OpDecorate %rIndex Location 3
               OpDecorate %22 NonUniform
               OpDecorate %30 NonUniform
               OpDecorate %position Flat
               OpDecorate %position Location 0
               OpDecorate %normalpos Flat
               OpDecorate %normalpos Location 1
               OpDecorate %vIndex Flat
               OpDecorate %vIndex Location 2
               OpDecorate %gIndex Flat
               OpDecorate %gIndex Location 4
               OpDecorate %bIndex Flat
               OpDecorate %bIndex Location 5
               OpDecorate %aIndex Flat
               OpDecorate %aIndex Location 6
       %void = OpTypeVoid
          %3 = OpTypeFunction %void
      %float = OpTypeFloat 32
    %v4float = OpTypeVector %float 4
%_ptr_Output_v4float = OpTypePointer Output %v4float
  %FragColor = OpVariable %_ptr_Output_v4float Output
         %10 = OpTypeImage %float 2D 0 0 0 1 Unknown
         %11 = OpTypeSampledImage %10
%_runtimearr_11 = OpTypeRuntimeArray %11
%_ptr_UniformConstant__runtimearr_11 = OpTypePointer UniformConstant %_runtimearr_11
       %data = OpVariable %_ptr_UniformConstant__runtimearr_11 UniformConstant
        %int = OpTypeInt 32 1
%_ptr_Input_int = OpTypePointer Input %int
     %rIndex = OpVariable %_ptr_Input_int Input
%_ptr_UniformConstant_11 = OpTypePointer UniformConstant %11
    %v2float = OpTypeVector %float 2
    %float_0 = OpConstant %float 0
      %int_1 = OpConstant %int 1
         %25 = OpConstantComposite %v2float %float_0 %float_0
%_ptr_Input_v4float = OpTypePointer Input %v4float
   %position = OpVariable %_ptr_Input_v4float Input
%_ptr_Input_v2float = OpTypePointer Input %v2float
  %normalpos = OpVariable %_ptr_Input_v2float Input
     %vIndex = OpVariable %_ptr_Input_int Input
     %gIndex = OpVariable %_ptr_Input_int Input
     %bIndex = OpVariable %_ptr_Input_int Input
     %aIndex = OpVariable %_ptr_Input_int Input
       %main = OpFunction %void None %3
          %5 = OpLabel
         %18 = OpLoad %int %rIndex
         %19 = OpCopyObject %int %18
         %21 = OpAccessChain %_ptr_UniformConstant_11 %data %19
         %22 = OpLoad %11 %21
          %26 = OpLoad %int %rIndex
          %27 = OpCopyObject %int %26
          %28 = OpAccessChain %_ptr_UniformConstant_11 %data %27
          %29 = OpLoad %11 %28
          %30 = OpImage %10 %29
          %31 = OpImageQueryLevels %int %30
          %33 = OpISub %int %31 %int_1
          %34 = OpConvertSToF %float %33
          %35 = OpImageSampleExplicitLod %v4float %22 %25 Lod %34
                OpStore %FragColor %35
               OpReturn
               OpFunctionEnd
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) buffer Data { vec4 cnew, cold; } data[4];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) buffer Data { vec4 cnew, cold; } data[4];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
  if (gIndex != 0) data[nonuniformEXT(gIndex)].cnew = data[nonuniformEXT(rIndex)].cold;    
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) buffer Data { vec4 cnew, cold; } data[4];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  FragColor = data[nonuniformEXT(rIndex)].cold;
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(rgba32f,set=0, binding = 0) uniform imageBuffer data[4];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(rgba32f,set=0, binding = 0) uniform imageBuffer data[4];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
  if (gIndex != 0) imageStore(data[nonuniformEXT(gIndex)], 1, imageLoad(data[nonuniformEXT(rIndex)], 0));    
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(rgba32f,set=0, binding = 0) uniform imageBuffer data[4];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  FragColor = imageLoad(data[nonuniformEXT(rIndex)], 0);
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform samplerBuffer data[16];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform samplerBuffer data[16];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  FragColor = texelFetch(data[nonuniformEXT(rIndex)], 0);
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform Data { vec4 c; } data[12];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform Data { vec4 c; } data[12];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  FragColor = data[nonuniformEXT(rIndex)].c;
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform sampler2D data[16];
layout(location = 0) in  vec4  in_position;    
layout(location = 1) in  vec2  in_normalpos;    
layout(location = 2) in  ivec4 index;            
layout(location = 0) out vec2  normalpos;        
layout(location = 1) out int   rIndex;            
layout(location = 2) out int   gIndex;            
void main(void)                                
{                                                
    gl_PointSize = 0.2f;                        
    normalpos = in_normalpos;                    
    gl_Position = in_position;                    
    rIndex = index.x;                            
    gIndex = index.y;                            
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(set=0, binding = 0) uniform sampler2D data[16];
layout(location = 0) out vec4     FragColor;    
layout(location = 0) in flat vec2 normalpos;    
layout(location = 1) in flat int  rIndex;        
layout(location = 2) in flat int  gIndex;        
void main(void)                                
{                                                
  FragColor = texture(    data[nonuniformEXT(rIndex)], uvec2(0,0)   );
}                                            
#version 450

#extension GL_EXT_nonuniform_qualifier : require    
layout(r32ui,set=0, binding = 0) uniform uimage2D data[4];
layout(r32ui,set=0,binding=1) uniform uimage2D idxs;
layout(constant_id=0) const int local_size_x_val = 1;                
layout(constant_id=1) const int local_size_y_val = 1;                
layout(constant_id=2) const int local_size_z_val = 1;                
layout(local_size_x_id=0,local_size_y_id=1,local_size_z_id=2) in;    
void main(void)                                                    
{                                                                    
  const int xCoord = int(gl_WorkGroupID.x * gl_WorkGroupSize.x + gl_LocalInvocationID.x);
  const int yCoord = int(gl_WorkGroupID.y);
  uvec4 c = imageLoad(idxs, ivec2(xCoord, yCoord));
  imageAtomicAdd( data[nonuniformEXT(c.r)], ivec2(0, 0), 1);
}                                            
