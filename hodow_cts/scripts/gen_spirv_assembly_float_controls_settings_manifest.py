#!/usr/bin/env python3
"""Writes shaders/manifest/spirv_assembly_float_controls_settings.toml: dEQP-VK.spirv_assembly.instruction.compute.float_controls.independence_settings.*
(vktSpvAsmFloatControlsTests.cpp, `ComputeTestGroupBuilder::createSettingsTests`: 64 compute cases that add two values in each float width with a
different rounding mode or denorm behaviour per width).

The assembly is what `ComputeTestGroupBuilder::fillShaderSpec(SettingsTestCaseInfo)` builds from `m_settingsShaderTemplate` and the `TypeSnippets` of each
width; `spec` carries the mode, the independence setting and the option of each width for src/vkt/tests/spirv_assembly/float_controls_tests.rs.

    python3 hodow_cts/scripts/gen_spirv_assembly_float_controls_settings_manifest.py

A pure text generator: no spirv-as and no cargo.
"""

import json
from pathlib import Path

CRATE = Path(__file__).resolve().parent.parent
OUT = CRATE / "shaders" / "manifest" / "spirv_assembly_float_controls_settings.toml"
SOURCE = "external/vulkancts/modules/vulkan/spirv_assembly/vktSpvAsmFloatControlsTests.cpp"
TEMPLATE = "spirv_assembly/source.asm"

BEHAVIOR_NAMES = {
    "rte": "RoundingModeRTE",
    "rtz": "RoundingModeRTZ",
    "preserve": "DenormPreserve",
    "flush": "DenormFlushToZero",
}

SETTINGS_TEMPLATE = (
    "OpCapability Shader\n"
    "${capabilities}"
    'OpExtension "SPV_KHR_float_controls"\n'
    "${extensions}"
    '%std450 = OpExtInstImport "GLSL.std.450"\n'
    "OpMemoryModel Logical GLSL450\n"
    'OpEntryPoint GLCompute %main "main" %id\n'
    "OpExecutionMode %main LocalSize 1 1 1\n"
    "${execution_modes}"
    "OpDecorate %SSBO_in BufferBlock\n"
    "OpDecorate %ssbo_in DescriptorSet 0\n"
    "OpDecorate %ssbo_in Binding 0\n"
    "OpDecorate %ssbo_in NonWritable\n"
    "${io_annotations}"
    "OpDecorate %id BuiltIn GlobalInvocationId\n"
    "%type_void            = OpTypeVoid\n"
    "%type_voidf           = OpTypeFunction %type_void\n"
    "%type_u32             = OpTypeInt 32 0\n"
    "%type_i32             = OpTypeInt 32 1\n"
    "%type_i32_fptr        = OpTypePointer Function %type_i32\n"
    "%type_u32_vec3        = OpTypeVector %type_u32 3\n"
    "%type_u32_vec3_ptr    = OpTypePointer Input %type_u32_vec3\n"
    "%c_i32_0              = OpConstant %type_i32 0\n"
    "%c_i32_1              = OpConstant %type_i32 1\n"
    "%c_i32_2              = OpConstant %type_i32 2\n"
    "${types}"
    "%SSBO_in              = OpTypeStruct ${in_struct}\n"
    "%up_SSBO_in           = OpTypePointer Uniform %SSBO_in\n"
    "%ssbo_in              = OpVariable %up_SSBO_in Uniform\n"
    "${out_definitions}"
    "%id                   = OpVariable %type_u32_vec3_ptr Input\n"
    "%main                 = OpFunction %type_void None %type_voidf\n"
    "%label                = OpLabel\n"
    "${commands}"
    "${save_result}"
    "OpReturn\n"
    "OpFunctionEnd\n"
)


def specialize(template, values):
    for key, value in values.items():
        template = template.replace("${" + key + "}", value)
    return template


def type_name(width):
    return f"_f{width}"


def min_type_definitions(width):
    name = type_name(width)
    return (
        f"%type{name}             = OpTypeFloat {width}\n"
        f"%type{name}_uptr        = OpTypePointer Uniform %type{name}\n"
        f"%type{name}_arr_2       = OpTypeArray %type{name} %c_i32_2\n"
    )


def array_stride(width):
    return str(width // 8)


def multi_output_annotations(width):
    name = type_name(width)
    return (
        f"OpMemberDecorate %SSBO{name}_out 0 Offset 0\n"
        f"OpDecorate %type{name}_arr_2 ArrayStride {array_stride(width)}\n"
        f"OpDecorate %SSBO{name}_out BufferBlock\n"
        f"OpDecorate %ssbo{name}_out DescriptorSet 0\n"
    )


def multi_output_definitions(width):
    name = type_name(width)
    return (
        f"%SSBO{name}_out         = OpTypeStruct %type{name}\n"
        f"%up_SSBO{name}_out      = OpTypePointer Uniform %SSBO{name}_out\n"
        f"%ssbo{name}_out         = OpVariable %up_SSBO{name}_out Uniform\n"
    )


def multi_arguments_from_input(width, attr):
    name = type_name(width)
    return (
        f"%arg1{name}_loc         = OpAccessChain %type{name}_uptr %ssbo_in %c_i32_{attr} %c_i32_0\n"
        f"%arg2{name}_loc         = OpAccessChain %type{name}_uptr %ssbo_in %c_i32_{attr} %c_i32_1\n"
        f"%arg1{name}             = OpLoad %type{name} %arg1{name}_loc\n"
        f"%arg2{name}             = OpLoad %type{name} %arg2{name}_loc\n"
    )


def multi_store_results(width):
    name = type_name(width)
    return (
        f"%outloc{width}             = OpAccessChain %type{name}_uptr %ssbo{name}_out %c_i32_0\n"
        f"                        OpStore %outloc{width} %result{width}\n"
    )


FP16_TYPE_DEFINITIONS = (
    "%type_u32_uptr       = OpTypePointer Uniform %type_u32\n%type_u32_arr_1      = OpTypeArray %type_u32 %c_i32_1\n"
)
FP16_MULTI_OUTPUT_ANNOTATIONS = (
    "OpMemberDecorate %SSBO_u32_out 0 Offset 0\n"
    "OpDecorate %type_u32_arr_1 ArrayStride 4\n"
    "OpDecorate %SSBO_u32_out BufferBlock\n"
    "OpDecorate %ssbo_u32_out DescriptorSet 0\n"
)
FP16_MULTI_OUTPUT_DEFINITIONS = (
    "%c_f16_0              = OpConstant %type_f16 0.0\n"
    "%SSBO_u32_out         = OpTypeStruct %type_u32\n"
    "%up_SSBO_u32_out      = OpTypePointer Uniform %SSBO_u32_out\n"
    "%ssbo_u32_out         = OpVariable %up_SSBO_u32_out Uniform\n"
)


def fp16_multi_arguments_from_input(attr):
    return (
        f"%arg_u32_loc         = OpAccessChain %type_u32_uptr %ssbo_in %c_i32_{attr} %c_i32_0\n"
        "%arg_u32             = OpLoad %type_u32 %arg_u32_loc\n"
        "%arg_f16_vec2        = OpBitcast %type_f16_vec2 %arg_u32\n"
        "%arg1_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 0\n"
        "%arg2_f16            = OpCompositeExtract %type_f16 %arg_f16_vec2 1\n"
    )


FP16_MULTI_STORE_RESULTS = (
    "%outloc_u32            = OpAccessChain %type_u32_uptr %ssbo_u32_out %c_i32_0\n"
    "%result16_vec2 = OpCompositeConstruct %type_f16_vec2 %result16 %c_f16_0\n"
    "%result_u32            = OpBitcast %type_u32 %result16_vec2\n"
    "                        OpStore %outloc_u32 %result_u32\n"
)


def settings_code(mode, options, fp16_without_16bit_storage):
    behavior = {width: BEHAVIOR_NAMES[option] for width, option in options.items() if option != "none"}
    if mode == "rounding":
        capabilities = "OpCapability RoundingModeRTE\nOpCapability RoundingModeRTZ\n"
    else:
        capabilities = "OpCapability DenormPreserve\nOpCapability DenormFlushToZero\n"

    attribute_index = 0
    attribute_offset = 0
    extensions = ""
    execution_modes = ""
    io_annotations = ""
    types = ""
    in_struct = ""
    out_definitions = ""
    commands = ""
    save_result = ""

    for width in (64, 32, 16):
        if options[width] == "none":
            continue
        name = type_name(width)
        attribute = str(attribute_index)
        if width == 64:
            capabilities += "OpCapability Float64\n"
        if width == 16 and fp16_without_16bit_storage:
            capabilities += "OpCapability Float16\n"
            execution_modes += f"OpExecutionMode %main {behavior[width]} 16\n"
            io_annotations += (
                f"OpMemberDecorate %SSBO_in {attribute} Offset {attribute_offset}\n"
                + FP16_MULTI_OUTPUT_ANNOTATIONS
                + f"OpDecorate %ssbo_u32_out Binding {attribute_index + 1}\n"
            )
            types += (
                min_type_definitions(16) + FP16_TYPE_DEFINITIONS + "%type_f16_vec2        = OpTypeVector %type_f16 2\n"
            )
            in_struct += " %type_u32_arr_1"
            out_definitions += FP16_MULTI_OUTPUT_DEFINITIONS
            commands += (
                fp16_multi_arguments_from_input(attribute)
                + "%result16             = OpFAdd %type_f16 %arg1_f16 %arg2_f16\n"
            )
            save_result += FP16_MULTI_STORE_RESULTS
            continue
        if width == 16:
            capabilities += "OpCapability StorageUniform16\nOpCapability Float16\n"
            extensions += 'OpExtension "SPV_KHR_16bit_storage"\n'
        execution_modes += f"OpExecutionMode %main {behavior[width]} {width}\n"
        io_annotations += (
            f"OpMemberDecorate %SSBO_in {attribute} Offset {attribute_offset}\n"
            + multi_output_annotations(width)
            + f"OpDecorate %ssbo{name}_out Binding {attribute_index + 1}\n"
        )
        types += min_type_definitions(width)
        in_struct += f" %type{name}_arr_2"
        out_definitions += multi_output_definitions(width)
        commands += (
            multi_arguments_from_input(width, attribute)
            + f"%result{width}             = OpFAdd %type{name} %arg1{name} %arg2{name}\n"
        )
        save_result += multi_store_results(width)
        if width != 16:
            attribute_offset += 2 * (width // 8)
        attribute_index += 1

    return specialize(
        SETTINGS_TEMPLATE,
        {
            "capabilities": capabilities,
            "extensions": extensions,
            "execution_modes": execution_modes,
            "io_annotations": io_annotations,
            "types": types,
            "in_struct": in_struct,
            "out_definitions": out_definitions,
            "commands": commands,
            "save_result": save_result,
        },
    )


# name, independence, fp16, fp32, fp64
ROUNDING_TWO = [
    ("rounding_ind_all_fp16_rte_fp32_rtz", "all", "rte", "rtz", "none"),
    ("rounding_ind_all_fp16_rtz_fp32_rte", "all", "rtz", "rte", "none"),
    ("rounding_ind_32_fp16_rte_fp32_rtz", "32", "rte", "rtz", "none"),
    ("rounding_ind_32_fp16_rtz_fp32_rte", "32", "rtz", "rte", "none"),
    ("rounding_ind_all_fp16_rte_fp64_rtz", "all", "rte", "none", "rtz"),
    ("rounding_ind_all_fp16_rtz_fp64_rte", "all", "rtz", "none", "rte"),
]
ROUNDING_TWO_NO_FP16 = [
    ("rounding_ind_all_fp32_rte_fp64_rtz", "all", "none", "rte", "rtz"),
    ("rounding_ind_all_fp32_rtz_fp64_rte", "all", "none", "rtz", "rte"),
    ("rounding_ind_32_fp32_rte_fp64_rtz", "32", "none", "rte", "rtz"),
    ("rounding_ind_32_fp32_rtz_fp64_rte", "32", "none", "rtz", "rte"),
]
ROUNDING_THREE = [
    ("rounding_ind_all_fp16_rtz_fp32_rte_fp64_rtz", "all", "rtz", "rte", "rtz"),
    ("rounding_ind_32_fp16_rtz_fp32_rte_fp64_rtz", "32", "rtz", "rte", "rtz"),
    ("rounding_ind_all_fp16_rte_fp32_rtz_fp64_rte", "all", "rte", "rtz", "rte"),
    ("rounding_ind_32_fp16_rte_fp32_rtz_fp64_rte", "32", "rte", "rtz", "rte"),
    ("rounding_ind_all_fp16_rtz_fp32_rtz_fp64_rte", "all", "rtz", "rtz", "rte"),
    ("rounding_ind_all_fp16_rtz_fp32_rte_fp64_rte", "all", "rtz", "rte", "rte"),
    ("rounding_ind_all_fp16_rte_fp32_rte_fp64_rtz", "all", "rte", "rte", "rtz"),
    ("rounding_ind_all_fp16_rte_fp32_rtz_fp64_rtz", "all", "rte", "rtz", "rtz"),
]
DENORM_TWO = [
    ("denorm_ind_all_fp16_flush_fp32_preserve", "all", "flush", "preserve", "none"),
    ("denorm_ind_all_fp16_preserve_fp32_flush", "all", "preserve", "flush", "none"),
    ("denorm_ind_32_fp16_flush_fp32_preserve", "32", "flush", "preserve", "none"),
    ("denorm_ind_32_fp16_preserve_fp32_flush", "32", "preserve", "flush", "none"),
    ("denorm_ind_all_fp16_flush_fp64_preserve", "all", "flush", "none", "preserve"),
    ("denorm_ind_all_fp16_preserve_fp64_flush", "all", "preserve", "none", "flush"),
]
DENORM_TWO_NO_FP16 = [
    ("denorm_ind_all_fp32_flush_fp64_preserve", "all", "none", "flush", "preserve"),
    ("denorm_ind_all_fp32_preserve_fp64_flush", "all", "none", "preserve", "flush"),
    ("denorm_ind_32_fp32_flush_fp64_preserve", "32", "none", "flush", "preserve"),
    ("denorm_ind_32_fp32_preserve_fp64_flush", "32", "none", "preserve", "flush"),
]
DENORM_THREE = [
    ("denorm_ind_all_fp16_preserve_fp32_flush_fp64_preserve", "all", "preserve", "flush", "preserve"),
    ("denorm_ind_32_fp16_preserve_fp32_flush_fp64_preserve", "32", "preserve", "flush", "preserve"),
    ("denorm_ind_all_fp16_flush_fp32_preserve_fp64_flush", "all", "flush", "preserve", "flush"),
    ("denorm_ind_32_fp16_flush_fp32_preserve_fp64_flush", "32", "flush", "preserve", "flush"),
    ("denorm_ind_all_fp16_preserve_fp32_preserve_fp64_flush", "all", "preserve", "preserve", "flush"),
    ("denorm_ind_all_fp16_preserve_fp32_flush_fp64_flush", "all", "preserve", "flush", "flush"),
    ("denorm_ind_all_fp16_flush_fp32_flush_fp64_preserve", "all", "flush", "flush", "preserve"),
    ("denorm_ind_all_fp16_flush_fp32_preserve_fp64_preserve", "all", "flush", "preserve", "preserve"),
]


# The upstream order: rounding (two widths, three widths), denorm (two, three), then the same without 16bit storage for the cases that use fp16.
def with_mode(mode, rows):
    return [(name, mode, ind, fp16, fp32, fp64, False) for name, ind, fp16, fp32, fp64 in rows]


def build_cases():
    cases = []
    cases += with_mode("rounding", ROUNDING_TWO + ROUNDING_TWO_NO_FP16)
    cases += with_mode("rounding", ROUNDING_THREE)
    cases += with_mode("denorm", DENORM_TWO + DENORM_TWO_NO_FP16)
    cases += with_mode("denorm", DENORM_THREE)
    # Same fp16 tests but without requiring VK_KHR_16bit_storage: the cases that use fp16 (the "_nostorage" suffix).
    nostorage = []
    for mode, rows in (
        ("rounding", ROUNDING_TWO + ROUNDING_THREE),
        ("denorm", DENORM_TWO + DENORM_THREE),
    ):
        nostorage += [(name + "_nostorage", mode, ind, fp16, fp32, fp64, True) for name, ind, fp16, fp32, fp64 in rows]
    return cases + nostorage


def main():
    out = [
        "# Shader manifest for dEQP-VK.spirv_assembly.instruction.compute.float_controls.independence_settings.*\n#\n"
        "# @generated by hodow_cts/scripts/gen_spirv_assembly_float_controls_settings_manifest.py - do not hand-edit; `spec` is the mode, the independence setting and the option of each width of a case.\n\n"
        f'upstream_source = "{SOURCE}"\nrust_module = "spirv_assembly/float_controls_tests"\n'
    ]
    count = 0
    for name, mode, independence, fp16, fp32, fp64, nostorage in build_cases():
        options = {16: fp16, 32: fp32, 64: fp64}
        path = f"float_controls/independence_settings/{name}"
        const = "FLOAT_CONTROLS_SETTINGS_" + name.upper()
        spec = f"mode={mode};ind={independence};fp16={fp16};fp32={fp32};fp64={fp64};nostorage={int(nostorage)}"
        out.append(
            f'\n[[case]]\nname = "{path}"\nrust_const = "{const}"\nrust_type = "FloatControlsSettingsCase"\n'
            f'programs = [ {{ name = "comp", template = "{TEMPLATE}", stage = "asm" }} ]\n'
            f'params = {{ spec = {{ type = "str", value = "{spec}" }} }}\n'
            f"derived = {{ source = {json.dumps(repr(settings_code(mode, options, nostorage)))} }}\n"
        )
        count += 1
    OUT.write_text("".join(out), encoding="utf-8")
    print(f"wrote {count} cases")


if __name__ == "__main__":
    main()
