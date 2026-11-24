OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTZ 32
OpExecutionMode %main RoundingModeRTE 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 8
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f32_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTE 32
OpExecutionMode %main RoundingModeRTZ 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 8
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f32_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTZ 64
OpExecutionMode %main RoundingModeRTE 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTE 64
OpExecutionMode %main RoundingModeRTZ 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTZ 64
OpExecutionMode %main RoundingModeRTE 32
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTE 64
OpExecutionMode %main RoundingModeRTZ 32
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTZ 64
OpExecutionMode %main RoundingModeRTE 32
OpExecutionMode %main RoundingModeRTZ 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTE 64
OpExecutionMode %main RoundingModeRTZ 32
OpExecutionMode %main RoundingModeRTE 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTE 64
OpExecutionMode %main RoundingModeRTZ 32
OpExecutionMode %main RoundingModeRTZ 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTE 64
OpExecutionMode %main RoundingModeRTE 32
OpExecutionMode %main RoundingModeRTZ 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTZ 64
OpExecutionMode %main RoundingModeRTE 32
OpExecutionMode %main RoundingModeRTE 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTZ 64
OpExecutionMode %main RoundingModeRTZ 32
OpExecutionMode %main RoundingModeRTE 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormPreserve 32
OpExecutionMode %main DenormFlushToZero 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 8
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f32_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormFlushToZero 32
OpExecutionMode %main DenormPreserve 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 8
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f32_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormPreserve 64
OpExecutionMode %main DenormFlushToZero 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormFlushToZero 64
OpExecutionMode %main DenormPreserve 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormPreserve 64
OpExecutionMode %main DenormFlushToZero 32
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormFlushToZero 64
OpExecutionMode %main DenormPreserve 32
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormPreserve 64
OpExecutionMode %main DenormFlushToZero 32
OpExecutionMode %main DenormPreserve 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormFlushToZero 64
OpExecutionMode %main DenormPreserve 32
OpExecutionMode %main DenormFlushToZero 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormFlushToZero 64
OpExecutionMode %main DenormPreserve 32
OpExecutionMode %main DenormPreserve 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormFlushToZero 64
OpExecutionMode %main DenormFlushToZero 32
OpExecutionMode %main DenormPreserve 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormPreserve 64
OpExecutionMode %main DenormFlushToZero 32
OpExecutionMode %main DenormFlushToZero 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpCapability StorageUniform16
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
OpExtension "SPV_KHR_16bit_storage"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormPreserve 64
OpExecutionMode %main DenormPreserve 32
OpExecutionMode %main DenormFlushToZero 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_f16_out 0 Offset 0
OpDecorate %type_f16_arr_2 ArrayStride 2
OpDecorate %SSBO_f16_out BufferBlock
OpDecorate %ssbo_f16_out DescriptorSet 0
OpDecorate %ssbo_f16_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_f16_arr_2
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%SSBO_f16_out         = OpTypeStruct %type_f16
%up_SSBO_f16_out      = OpTypePointer Uniform %SSBO_f16_out
%ssbo_f16_out         = OpVariable %up_SSBO_f16_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg1_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg2_f16_loc         = OpAccessChain %type_f16_uptr %ssbo_in %c_i32_2 %c_i32_1
%arg1_f16             = OpLoad %type_f16 %arg1_f16_loc
%arg2_f16             = OpLoad %type_f16 %arg2_f16_loc
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc16             = OpAccessChain %type_f16_uptr %ssbo_f16_out %c_i32_0
                        OpStore %outloc16 %result16
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTZ 32
OpExecutionMode %main RoundingModeRTE 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 8
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f32_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTE 32
OpExecutionMode %main RoundingModeRTZ 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 8
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f32_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTZ 64
OpExecutionMode %main RoundingModeRTE 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTE 64
OpExecutionMode %main RoundingModeRTZ 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTZ 64
OpExecutionMode %main RoundingModeRTE 32
OpExecutionMode %main RoundingModeRTZ 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTE 64
OpExecutionMode %main RoundingModeRTZ 32
OpExecutionMode %main RoundingModeRTE 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTE 64
OpExecutionMode %main RoundingModeRTZ 32
OpExecutionMode %main RoundingModeRTZ 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTE 64
OpExecutionMode %main RoundingModeRTE 32
OpExecutionMode %main RoundingModeRTZ 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTZ 64
OpExecutionMode %main RoundingModeRTE 32
OpExecutionMode %main RoundingModeRTE 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability RoundingModeRTE
OpCapability RoundingModeRTZ
OpCapability Float64
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main RoundingModeRTZ 64
OpExecutionMode %main RoundingModeRTZ 32
OpExecutionMode %main RoundingModeRTE 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormPreserve 32
OpExecutionMode %main DenormFlushToZero 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 8
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f32_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormFlushToZero 32
OpExecutionMode %main DenormPreserve 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 8
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f32_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormPreserve 64
OpExecutionMode %main DenormFlushToZero 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormFlushToZero 64
OpExecutionMode %main DenormPreserve 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 2
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormPreserve 64
OpExecutionMode %main DenormFlushToZero 32
OpExecutionMode %main DenormPreserve 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormFlushToZero 64
OpExecutionMode %main DenormPreserve 32
OpExecutionMode %main DenormFlushToZero 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormFlushToZero 64
OpExecutionMode %main DenormPreserve 32
OpExecutionMode %main DenormPreserve 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormFlushToZero 64
OpExecutionMode %main DenormFlushToZero 32
OpExecutionMode %main DenormPreserve 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormPreserve 64
OpExecutionMode %main DenormFlushToZero 32
OpExecutionMode %main DenormFlushToZero 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
OpCapability Shader
OpCapability DenormPreserve
OpCapability DenormFlushToZero
OpCapability Float64
OpCapability Float16
OpExtension "SPV_KHR_float_controls"
%std450 = OpExtInstImport "GLSL.std.450"
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main "main" %id
OpExecutionMode %main LocalSize 1 1 1
OpExecutionMode %main DenormPreserve 64
OpExecutionMode %main DenormPreserve 32
OpExecutionMode %main DenormFlushToZero 16
OpDecorate %SSBO_in BufferBlock
OpDecorate %ssbo_in DescriptorSet 0
OpDecorate %ssbo_in Binding 0
OpDecorate %ssbo_in NonWritable
OpMemberDecorate %SSBO_in 0 Offset 0
OpMemberDecorate %SSBO_f64_out 0 Offset 0
OpDecorate %type_f64_arr_2 ArrayStride 8
OpDecorate %SSBO_f64_out BufferBlock
OpDecorate %ssbo_f64_out DescriptorSet 0
OpDecorate %ssbo_f64_out Binding 1
OpMemberDecorate %SSBO_in 1 Offset 16
OpMemberDecorate %SSBO_f32_out 0 Offset 0
OpDecorate %type_f32_arr_2 ArrayStride 4
OpDecorate %SSBO_f32_out BufferBlock
OpDecorate %ssbo_f32_out DescriptorSet 0
OpDecorate %ssbo_f32_out Binding 2
OpMemberDecorate %SSBO_in 2 Offset 24
OpMemberDecorate %SSBO_u32_out 0 Offset 0
OpDecorate %type_u32_arr_1 ArrayStride 4
OpDecorate %SSBO_u32_out BufferBlock
OpDecorate %ssbo_u32_out DescriptorSet 0
OpDecorate %ssbo_u32_out Binding 3
OpDecorate %id BuiltIn GlobalInvocationId
%type_void            = OpTypeVoid
%type_voidf           = OpTypeFunction %type_void
%type_u32             = OpTypeInt 32 0
%type_i32             = OpTypeInt 32 1
%type_i32_fptr        = OpTypePointer Function %type_i32
%type_u32_vec3        = OpTypeVector %type_u32 3
%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3
%c_i32_0              = OpConstant %type_i32 0
%c_i32_1              = OpConstant %type_i32 1
%c_i32_2              = OpConstant %type_i32 2
%type_f64             = OpTypeFloat 64
%type_f64_uptr        = OpTypePointer Uniform %type_f64
%type_f64_arr_2       = OpTypeArray %type_f64 %c_i32_2
%type_f32             = OpTypeFloat 32
%type_f32_uptr        = OpTypePointer Uniform %type_f32
%type_f32_arr_2       = OpTypeArray %type_f32 %c_i32_2
%type_f16             = OpTypeFloat 16
%type_f16_uptr        = OpTypePointer Uniform %type_f16
%type_f16_arr_2       = OpTypeArray %type_f16 %c_i32_2
%type_u32_uptr       = OpTypePointer Uniform %type_u32
%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1
%type_f16_vec2        = OpTypeVector %type_f16 2
%SSBO_in              = OpTypeStruct  %type_f64_arr_2 %type_f32_arr_2 %type_u32_arr_1
%up_SSBO_in           = OpTypePointer Uniform %SSBO_in
%ssbo_in              = OpVariable %up_SSBO_in Uniform
%SSBO_f64_out         = OpTypeStruct %type_f64
%up_SSBO_f64_out      = OpTypePointer Uniform %SSBO_f64_out
%ssbo_f64_out         = OpVariable %up_SSBO_f64_out Uniform
%SSBO_f32_out         = OpTypeStruct %type_f32
%up_SSBO_f32_out      = OpTypePointer Uniform %SSBO_f32_out
%ssbo_f32_out         = OpVariable %up_SSBO_f32_out Uniform
%c_f16_0              = OpConstant %type_f16 0.0
%SSBO_u32_out         = OpTypeStruct %type_u32
%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out
%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform
%id                   = OpVariable %type_u32_vec3_ptr Input
%main                 = OpFunction %type_void None %type_voidf
%label                = OpLabel
%arg1_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_0
%arg2_f64_loc         = OpAccessChain %type_f64_uptr %ssbo_in %c_i32_0 %c_i32_1
%arg1_f64             = OpLoad %type_f64 %arg1_f64_loc
%arg2_f64             = OpLoad %type_f64 %arg2_f64_loc
%result64             = OpFAdd %type_f64 %arg1_f64 %arg2_f64
%arg1_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_0
%arg2_f32_loc         = OpAccessChain %type_f32_uptr %ssbo_in %c_i32_1 %c_i32_1
%arg1_f32             = OpLoad %type_f32 %arg1_f32_loc
%arg2_f32             = OpLoad %type_f32 %arg2_f32_loc
%result32             = OpFAdd %type_f32 %arg1_f32 %arg2_f32
%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_2 %c_i32_0
%arg_u32             = OpLoad %type_u32 %arg_u32_loc
%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32
%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0
%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1
%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16
%outloc64             = OpAccessChain %type_f64_uptr %ssbo_f64_out %c_i32_0
                        OpStore %outloc64 %result64
%outloc32             = OpAccessChain %type_f32_uptr %ssbo_f32_out %c_i32_0
                        OpStore %outloc32 %result32
%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0
%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0
%result_u32            = OpBitcast %type_u32 %result16_vec2
                        OpStore %outloc_u32 %result_u32
OpReturn
OpFunctionEnd
