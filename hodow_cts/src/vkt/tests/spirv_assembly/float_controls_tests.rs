// SPDX-License-Identifier: Apache-2.0
//
// Derived from VK-GL-CTS:
//   external/vulkancts/modules/vulkan/spirv_assembly/vktSpvAsmFloatControlsTests.cpp
// Upstream revision: see hodow_cts/upstream/COMMIT
//
// Copyright (c) 2019 The Khronos Group Inc.
// Licensed under the Apache License, Version 2.0 (see LICENSE at the repo root).
//
// Modifications: rewritten in Rust for hodow_cts. Ported so far: the compute `independence_settings` group (`ComputeTestGroupBuilder::createSettingsTests`
// and `verifyIndependenceSettings`). The assembly of its 64 cases is in `shaders/manifest/spirv_assembly_float_controls_settings.toml` (written by
// `scripts/gen_spirv_assembly_float_controls_settings_manifest.py`); the `spec` of a case carries the mode, the independence setting and the option of
// each width. The operation cases (`input_args`, `generated_args`) and the graphics half are not ported. Where upstream's expected output buffer carries a
// ValueId, this one carries the expected bits of the result; for fp16, whose result may also be zero, the upper half of the 4 byte buffer is 0xffff.

use vulkanalia::prelude::v1_0::*;
use vulkanalia::vk::InstanceV1_1;

use super::compute_shader_case::{ComputeShaderSpec, Independence, RequiredFeature, SpvAsmComputeShaderCase};
use crate::generated::shaders::spirv_assembly_float_controls_settings::ALL_FLOAT_CONTROLS_SETTINGS_CASE;
use crate::tcu::{TestError, TestOutcome, TestStatus};
use crate::vk::programs::BinaryCollection;
use crate::vkt::{Context, TestCase, TestInstance};

/// The `rust_type` of the manifest entries: one case of `independence_settings`.
#[derive(Clone, Copy)]
pub struct FloatControlsSettingsCase {
    pub name: &'static str,
    pub spec: &'static str,
    pub programs: BinaryCollection,
}

/// `SettingsOption`
#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsOption {
    Unused,
    Rte,
    Rtz,
    Flush,
    Preserve,
}

impl SettingsOption {
    fn parse(value: &str) -> Self {
        match value {
            "none" => Self::Unused,
            "rte" => Self::Rte,
            "rtz" => Self::Rtz,
            "flush" => Self::Flush,
            "preserve" => Self::Preserve,
            other => panic!("unknown settings option {other:?}"),
        }
    }
}

/// The `TypeValues` entries the settings cases use, as the bits of each float width.
struct WidthValues {
    add_arg_a: u64,
    add_arg_b: u64,
    add_rtz_result: u64,
    add_rte_result: u64,
    denorm: u64,
    denorm_times_two: u64,
}

const FP16_VALUES: WidthValues = WidthValues {
    add_arg_a: 0x3c03,
    add_arg_b: 0x3c00,
    add_rtz_result: 0x4001,
    add_rte_result: 0x4002,
    denorm: 0x03f0,
    denorm_times_two: 0x07e0,
};

const FP32_VALUES: WidthValues = WidthValues {
    add_arg_a: 0x3f80_0003,
    add_arg_b: 0x3f80_0000,
    add_rtz_result: 0x4000_0001,
    add_rte_result: 0x4000_0002,
    denorm: 0x03f0,
    denorm_times_two: 0x07e0,
};

const FP64_VALUES: WidthValues = WidthValues {
    add_arg_a: 0x3ff0_0000_0000_0003,
    add_arg_b: 0x3ff0_0000_0000_0000,
    add_rtz_result: 0x4000_0000_0000_0001,
    add_rte_result: 0x4000_0000_0000_0002,
    denorm: 0x03f0,
    denorm_times_two: 0x07e0,
};

/// The upper half of an fp16 expected buffer when zero is an acceptable result as well (`V_ZERO_OR_DENORM_TIMES_TWO`).
const ZERO_OR_FLAG: u16 = 0xffff;

struct Settings {
    rounding: bool,
    denorm_independence_all: bool,
    options: [SettingsOption; 3],
    fp16_without_16bit_storage: bool,
}

fn parse(spec: &str) -> Settings {
    let field = |key: &str| {
        spec.split(';')
            .find_map(|entry| entry.strip_prefix(key).and_then(|rest| rest.strip_prefix('=')))
            .unwrap_or_else(|| panic!("no {key:?} in {spec:?}"))
    };
    Settings {
        rounding: field("mode") == "rounding",
        denorm_independence_all: field("ind") == "all",
        options: [
            SettingsOption::parse(field("fp16")),
            SettingsOption::parse(field("fp32")),
            SettingsOption::parse(field("fp64")),
        ],
        fp16_without_16bit_storage: field("nostorage") == "1",
    }
}

fn push_value(buffer: &mut Vec<u8>, bits: u64, width: u32) {
    buffer.extend_from_slice(&bits.to_le_bytes()[..(width / 8) as usize]);
}

/// `ComputeTestGroupBuilder::fillShaderSpec(SettingsTestCaseInfo)`
fn make_case(case: &FloatControlsSettingsCase, leaf: &str) -> Box<dyn TestCase> {
    let settings = parse(case.spec);
    let [fp16, fp32, fp64] = settings.options;
    let fp16_required = fp16 != SettingsOption::Unused;
    let fp64_required = fp64 != SettingsOption::Unused;

    let independence = if settings.denorm_independence_all {
        Independence::All
    } else {
        Independence::ThirtyTwoBitOnly
    };
    let float_controls_independence = if settings.rounding {
        (Independence::None, independence)
    } else {
        (independence, Independence::None)
    };

    let mut properties: Vec<(u32, &'static str)> = Vec::new();
    for (width, option) in [(16u32, fp16), (32, fp32), (64, fp64)] {
        let name = match option {
            SettingsOption::Unused => continue,
            SettingsOption::Rte => "RoundingModeRTE",
            SettingsOption::Rtz => "RoundingModeRTZ",
            SettingsOption::Flush => "DenormFlushToZero",
            SettingsOption::Preserve => "DenormPreserve",
        };
        properties.push((width, name));
    }

    // One input buffer with the arguments of every width, 64 bit first; upstream sizes it as if fp32 were always present.
    let mut input = Vec::new();
    let mut outputs: Vec<Vec<u8>> = Vec::new();
    for (width, option, values) in [
        (64u32, fp64, &FP64_VALUES),
        (32, fp32, &FP32_VALUES),
        (16, fp16, &FP16_VALUES),
    ] {
        if option == SettingsOption::Unused {
            continue;
        }
        let (arg_a, arg_b, result, zero_acceptable) = if settings.rounding {
            let result = if option == SettingsOption::Rte {
                values.add_rte_result
            } else {
                values.add_rtz_result
            };
            (values.add_arg_a, values.add_arg_b, result, false)
        } else if option == SettingsOption::Preserve {
            (values.denorm, values.denorm, values.denorm_times_two, false)
        } else if width == 16 {
            (values.denorm, values.denorm, values.denorm_times_two, true)
        } else {
            (values.denorm, values.denorm, 0, false)
        };
        push_value(&mut input, arg_a, width);
        push_value(&mut input, arg_b, width);

        let mut expected = Vec::new();
        push_value(&mut expected, result, width);
        if width == 16 {
            let flag = if zero_acceptable { ZERO_OR_FLAG } else { 0 };
            expected.extend_from_slice(&flag.to_le_bytes());
        }
        outputs.push(expected);
    }
    let input_size = (8 * usize::from(fp64_required) + 4 + 2 * usize::from(fp16_required)) * 2;
    input.resize(input_size, 0);

    let mut features = Vec::new();
    let mut extensions = Vec::new();
    if fp64_required {
        features.push(RequiredFeature::ShaderFloat64);
    }
    if fp16_required {
        if settings.fp16_without_16bit_storage {
            extensions.push("VK_KHR_shader_float16_int8".to_string());
            features.push(RequiredFeature::ShaderFloat16);
        } else {
            extensions.push("VK_KHR_16bit_storage".to_string());
            features.push(RequiredFeature::UniformAndStorageBuffer16BitAccess);
        }
    }
    extensions.push("VK_KHR_shader_float_controls".to_string());

    let spec = ComputeShaderSpec {
        inputs: vec![input],
        outputs,
        num_work_groups: [1, 1, 1],
        extensions,
        features,
        extra_float_controls_properties: properties,
        float_controls_independence: Some(float_controls_independence),
        verify_io: Some(verify_settings),
        ..Default::default()
    };

    Box::new(SpvAsmComputeShaderCase {
        name: leaf.to_string(),
        spec,
        programs: case.programs,
    })
}

/// `checkMixedFloats` with `compareBytes`: every output is compared, whichever fails. The width of each output follows from the sizes the spec was built
/// with (the input buffer is `(8 * fp64 + 4 + 2 * fp16) * 2` bytes, the outputs are in the order 64, 32, 16).
fn verify_settings(inputs: &[Vec<u8>], outputs: &[Vec<u8>], expected_outputs: &[Vec<u8>]) -> bool {
    if outputs.len() != expected_outputs.len() {
        return false;
    }
    let input_size = inputs.first().map_or(0, Vec::len);
    let has_fp64 = matches!(input_size, 24 | 28);
    let has_fp16 = matches!(input_size, 12 | 28);
    let Some(fp32_count) = outputs.len().checked_sub(usize::from(has_fp64) + usize::from(has_fp16)) else {
        return false;
    };
    let mut widths = Vec::new();
    if has_fp64 {
        widths.push(64u32);
    }
    if fp32_count == 1 {
        widths.push(32);
    }
    if has_fp16 {
        widths.push(16);
    }
    if widths.len() != outputs.len() {
        return false;
    }

    let mut all_results_are_correct = true;
    for ((width, output), expected) in widths.iter().zip(outputs).zip(expected_outputs).rev() {
        let bytes = (width / 8) as usize;
        let read = |buffer: &[u8]| {
            let mut value = [0u8; 8];
            value[..bytes].copy_from_slice(&buffer[..bytes]);
            u64::from_le_bytes(value)
        };
        let returned = read(output);
        let wanted = read(expected);
        let zero_acceptable = *width == 16 && u16::from_le_bytes([expected[2], expected[3]]) == ZERO_OR_FLAG;
        all_results_are_correct &= returned == wanted || (zero_acceptable && returned == 0);
    }
    all_results_are_correct
}

/// `verifyIndependenceSettings`: a case that needs no shader, run among the compute cases.
struct IndependenceSettingsCase;

impl TestCase for IndependenceSettingsCase {
    fn name(&self) -> &'static str {
        "independence_settings"
    }

    fn check_support(&self, context: &Context<'_>) -> Result<(), TestError> {
        context.require_device_functionality("VK_KHR_shader_float_controls")
    }

    fn programs(&self) -> BinaryCollection {
        BinaryCollection::new(&[])
    }

    fn create_instance<'a>(&'a self, context: &'a Context<'a>) -> Box<dyn TestInstance + 'a> {
        Box::new(IndependenceSettingsInstance { context })
    }
}

struct IndependenceSettingsInstance<'a> {
    context: &'a Context<'a>,
}

impl TestInstance for IndependenceSettingsInstance<'_> {
    fn iterate(&mut self) -> TestOutcome {
        let context = self.context;
        let mut float16_int8 = vk::PhysicalDeviceShaderFloat16Int8Features::default();
        let mut features2 = vk::PhysicalDeviceFeatures2::builder().push_next(&mut float16_int8);
        unsafe {
            context
                .get_instance()
                .get_physical_device_features2(context.get_physical_device(), &mut features2);
        };
        let is_float16_supported = float16_int8.shader_float16 != vk::FALSE;
        let is_float64_supported = context.get_device_features().shader_float64 != vk::FALSE;

        let mut properties = vk::PhysicalDeviceFloatControlsProperties::default();
        let mut properties2 = vk::PhysicalDeviceProperties2::builder().push_next(&mut properties);
        unsafe {
            context
                .get_instance()
                .get_physical_device_properties2(context.get_physical_device(), &mut properties2);
        };

        let fail = |feature_group: &str| {
            Ok(TestStatus::fail(format!(
                "{feature_group} features should be set to the same value"
            )))
        };

        // Each pair is (fp16, fp32, fp64) of one property: the first group holds the rounding modes, the second the denorm settings.
        let groups = [
            (
                properties.rounding_mode_independence,
                [
                    (
                        properties.shader_rounding_mode_rte_float16,
                        properties.shader_rounding_mode_rte_float32,
                        properties.shader_rounding_mode_rte_float64,
                        "shaderRoundingModeRTEFloat",
                    ),
                    (
                        properties.shader_rounding_mode_rtz_float16,
                        properties.shader_rounding_mode_rtz_float32,
                        properties.shader_rounding_mode_rtz_float64,
                        "shaderRoundingModeRTZFloat",
                    ),
                ],
            ),
            (
                properties.denorm_behavior_independence,
                [
                    (
                        properties.shader_denorm_flush_to_zero_float16,
                        properties.shader_denorm_flush_to_zero_float32,
                        properties.shader_denorm_flush_to_zero_float64,
                        "shaderDenormFlushToZeroFloat",
                    ),
                    (
                        properties.shader_denorm_preserve_float16,
                        properties.shader_denorm_preserve_float32,
                        properties.shader_denorm_preserve_float64,
                        "shaderDenormPreserveFloat",
                    ),
                ],
            ),
        ];

        for (independence, group) in groups {
            if independence == vk::ShaderFloatControlsIndependence::NONE {
                for (fp16, fp32, fp64, name) in group {
                    if (is_float16_supported && fp16 != fp32) || (is_float64_supported && fp32 != fp64) {
                        return fail(&format!("{name}*"));
                    }
                }
            } else if is_float16_supported
                && is_float64_supported
                && independence == vk::ShaderFloatControlsIndependence::_32_BIT_ONLY
            {
                for (fp16, _, fp64, name) in group {
                    if fp16 != fp64 {
                        return fail(&format!("{name}16 and 64"));
                    }
                }
            }
        }

        Ok(TestStatus::pass("Pass"))
    }
}

/// `ComputeTestGroupBuilder::createSettingsTests`, as the groups of each case path below `compute` and the case.
pub fn create_float_controls_cases() -> Vec<(Vec<&'static str>, Box<dyn TestCase>)> {
    let mut cases: Vec<(Vec<&'static str>, Box<dyn TestCase>)> = ALL_FLOAT_CONTROLS_SETTINGS_CASE
        .iter()
        .map(|case| {
            let mut segments: Vec<&'static str> = case.name.split('/').collect();
            let leaf = segments.pop().expect("a case name has a leaf");
            (segments, make_case(case, leaf))
        })
        .collect();
    cases.push((
        vec!["float_controls", "independence_settings"],
        Box::new(IndependenceSettingsCase),
    ));
    cases
}
