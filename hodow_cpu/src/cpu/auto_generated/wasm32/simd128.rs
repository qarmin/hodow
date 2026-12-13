mod f32x4;
mod f64x2;
mod i16x8;
mod i32x4;
mod i64x2;
mod i8x16;
mod u16x8;
mod u32x4;
mod u64x2;
mod u8x16;
mod v128;

use crate::cpu::auto_generated::wasm32::simd128::f32x4::*;
use crate::cpu::auto_generated::wasm32::simd128::f64x2::*;
use crate::cpu::auto_generated::wasm32::simd128::i8x16::*;
use crate::cpu::auto_generated::wasm32::simd128::i16x8::*;
use crate::cpu::auto_generated::wasm32::simd128::i32x4::*;
use crate::cpu::auto_generated::wasm32::simd128::i64x2::*;
use crate::cpu::auto_generated::wasm32::simd128::u8x16::*;
use crate::cpu::auto_generated::wasm32::simd128::u16x8::*;
use crate::cpu::auto_generated::wasm32::simd128::u32x4::*;
use crate::cpu::auto_generated::wasm32::simd128::u64x2::*;
use crate::cpu::auto_generated::wasm32::simd128::v128::*;

use crate::cpu::{ExtensionTest, TestFunction};

#[allow(non_camel_case_types)]
pub struct SIMD128;

impl ExtensionTest for SIMD128 {
    fn get_name() -> &'static str {
        "wasm32::SIMD128"
    }

    fn get_tests() -> &'static [(TestFunction, &'static str)] {
        &[
            (test_wasm32_simd128_v128_load, "test_wasm32_simd128_v128_load"),
            (
                test_wasm32_simd128_i16x8_load_extend_i8x8,
                "test_wasm32_simd128_i16x8_load_extend_i8x8",
            ),
            (
                test_wasm32_simd128_i16x8_load_extend_u8x8,
                "test_wasm32_simd128_i16x8_load_extend_u8x8",
            ),
            (
                test_wasm32_simd128_i32x4_load_extend_i16x4,
                "test_wasm32_simd128_i32x4_load_extend_i16x4",
            ),
            (
                test_wasm32_simd128_i32x4_load_extend_u16x4,
                "test_wasm32_simd128_i32x4_load_extend_u16x4",
            ),
            (
                test_wasm32_simd128_i64x2_load_extend_i32x2,
                "test_wasm32_simd128_i64x2_load_extend_i32x2",
            ),
            (
                test_wasm32_simd128_i64x2_load_extend_u32x2,
                "test_wasm32_simd128_i64x2_load_extend_u32x2",
            ),
            (
                test_wasm32_simd128_v128_load8_splat,
                "test_wasm32_simd128_v128_load8_splat",
            ),
            (
                test_wasm32_simd128_v128_load16_splat,
                "test_wasm32_simd128_v128_load16_splat",
            ),
            (
                test_wasm32_simd128_v128_load32_splat,
                "test_wasm32_simd128_v128_load32_splat",
            ),
            (
                test_wasm32_simd128_v128_load64_splat,
                "test_wasm32_simd128_v128_load64_splat",
            ),
            (
                test_wasm32_simd128_v128_load32_zero,
                "test_wasm32_simd128_v128_load32_zero",
            ),
            (
                test_wasm32_simd128_v128_load64_zero,
                "test_wasm32_simd128_v128_load64_zero",
            ),
            (test_wasm32_simd128_v128_store, "test_wasm32_simd128_v128_store"),
            (
                test_wasm32_simd128_v128_load8_lane,
                "test_wasm32_simd128_v128_load8_lane",
            ),
            (
                test_wasm32_simd128_v128_load16_lane,
                "test_wasm32_simd128_v128_load16_lane",
            ),
            (
                test_wasm32_simd128_v128_load32_lane,
                "test_wasm32_simd128_v128_load32_lane",
            ),
            (
                test_wasm32_simd128_v128_load64_lane,
                "test_wasm32_simd128_v128_load64_lane",
            ),
            (
                test_wasm32_simd128_v128_store8_lane,
                "test_wasm32_simd128_v128_store8_lane",
            ),
            (
                test_wasm32_simd128_v128_store16_lane,
                "test_wasm32_simd128_v128_store16_lane",
            ),
            (
                test_wasm32_simd128_v128_store32_lane,
                "test_wasm32_simd128_v128_store32_lane",
            ),
            (
                test_wasm32_simd128_v128_store64_lane,
                "test_wasm32_simd128_v128_store64_lane",
            ),
            (test_wasm32_simd128_i8x16, "test_wasm32_simd128_i8x16"),
            (test_wasm32_simd128_u8x16, "test_wasm32_simd128_u8x16"),
            (test_wasm32_simd128_i16x8, "test_wasm32_simd128_i16x8"),
            (test_wasm32_simd128_u16x8, "test_wasm32_simd128_u16x8"),
            (test_wasm32_simd128_i32x4, "test_wasm32_simd128_i32x4"),
            (test_wasm32_simd128_u32x4, "test_wasm32_simd128_u32x4"),
            (test_wasm32_simd128_i64x2, "test_wasm32_simd128_i64x2"),
            (test_wasm32_simd128_u64x2, "test_wasm32_simd128_u64x2"),
            (test_wasm32_simd128_f32x4, "test_wasm32_simd128_f32x4"),
            (test_wasm32_simd128_f64x2, "test_wasm32_simd128_f64x2"),
            (test_wasm32_simd128_i8x16_shuffle, "test_wasm32_simd128_i8x16_shuffle"),
            (test_wasm32_simd128_i16x8_shuffle, "test_wasm32_simd128_i16x8_shuffle"),
            (test_wasm32_simd128_i32x4_shuffle, "test_wasm32_simd128_i32x4_shuffle"),
            (test_wasm32_simd128_i64x2_shuffle, "test_wasm32_simd128_i64x2_shuffle"),
            (
                test_wasm32_simd128_i8x16_extract_lane,
                "test_wasm32_simd128_i8x16_extract_lane",
            ),
            (
                test_wasm32_simd128_u8x16_extract_lane,
                "test_wasm32_simd128_u8x16_extract_lane",
            ),
            (
                test_wasm32_simd128_i8x16_replace_lane,
                "test_wasm32_simd128_i8x16_replace_lane",
            ),
            (
                test_wasm32_simd128_u8x16_replace_lane,
                "test_wasm32_simd128_u8x16_replace_lane",
            ),
            (
                test_wasm32_simd128_i16x8_extract_lane,
                "test_wasm32_simd128_i16x8_extract_lane",
            ),
            (
                test_wasm32_simd128_u16x8_extract_lane,
                "test_wasm32_simd128_u16x8_extract_lane",
            ),
            (
                test_wasm32_simd128_i16x8_replace_lane,
                "test_wasm32_simd128_i16x8_replace_lane",
            ),
            (
                test_wasm32_simd128_u16x8_replace_lane,
                "test_wasm32_simd128_u16x8_replace_lane",
            ),
            (
                test_wasm32_simd128_i32x4_extract_lane,
                "test_wasm32_simd128_i32x4_extract_lane",
            ),
            (
                test_wasm32_simd128_u32x4_extract_lane,
                "test_wasm32_simd128_u32x4_extract_lane",
            ),
            (
                test_wasm32_simd128_i32x4_replace_lane,
                "test_wasm32_simd128_i32x4_replace_lane",
            ),
            (
                test_wasm32_simd128_u32x4_replace_lane,
                "test_wasm32_simd128_u32x4_replace_lane",
            ),
            (
                test_wasm32_simd128_i64x2_extract_lane,
                "test_wasm32_simd128_i64x2_extract_lane",
            ),
            (
                test_wasm32_simd128_u64x2_extract_lane,
                "test_wasm32_simd128_u64x2_extract_lane",
            ),
            (
                test_wasm32_simd128_i64x2_replace_lane,
                "test_wasm32_simd128_i64x2_replace_lane",
            ),
            (
                test_wasm32_simd128_u64x2_replace_lane,
                "test_wasm32_simd128_u64x2_replace_lane",
            ),
            (
                test_wasm32_simd128_f32x4_extract_lane,
                "test_wasm32_simd128_f32x4_extract_lane",
            ),
            (
                test_wasm32_simd128_f32x4_replace_lane,
                "test_wasm32_simd128_f32x4_replace_lane",
            ),
            (
                test_wasm32_simd128_f64x2_extract_lane,
                "test_wasm32_simd128_f64x2_extract_lane",
            ),
            (
                test_wasm32_simd128_f64x2_replace_lane,
                "test_wasm32_simd128_f64x2_replace_lane",
            ),
            (test_wasm32_simd128_i8x16_swizzle, "test_wasm32_simd128_i8x16_swizzle"),
            (test_wasm32_simd128_i8x16_splat, "test_wasm32_simd128_i8x16_splat"),
            (test_wasm32_simd128_u8x16_splat, "test_wasm32_simd128_u8x16_splat"),
            (test_wasm32_simd128_i16x8_splat, "test_wasm32_simd128_i16x8_splat"),
            (test_wasm32_simd128_u16x8_splat, "test_wasm32_simd128_u16x8_splat"),
            (test_wasm32_simd128_i32x4_splat, "test_wasm32_simd128_i32x4_splat"),
            (test_wasm32_simd128_u32x4_splat, "test_wasm32_simd128_u32x4_splat"),
            (test_wasm32_simd128_i64x2_splat, "test_wasm32_simd128_i64x2_splat"),
            (test_wasm32_simd128_u64x2_splat, "test_wasm32_simd128_u64x2_splat"),
            (test_wasm32_simd128_f32x4_splat, "test_wasm32_simd128_f32x4_splat"),
            (test_wasm32_simd128_f64x2_splat, "test_wasm32_simd128_f64x2_splat"),
            (test_wasm32_simd128_i8x16_eq, "test_wasm32_simd128_i8x16_eq"),
            (test_wasm32_simd128_i8x16_ne, "test_wasm32_simd128_i8x16_ne"),
            (test_wasm32_simd128_i8x16_lt, "test_wasm32_simd128_i8x16_lt"),
            (test_wasm32_simd128_u8x16_lt, "test_wasm32_simd128_u8x16_lt"),
            (test_wasm32_simd128_i8x16_gt, "test_wasm32_simd128_i8x16_gt"),
            (test_wasm32_simd128_u8x16_gt, "test_wasm32_simd128_u8x16_gt"),
            (test_wasm32_simd128_i8x16_le, "test_wasm32_simd128_i8x16_le"),
            (test_wasm32_simd128_u8x16_le, "test_wasm32_simd128_u8x16_le"),
            (test_wasm32_simd128_i8x16_ge, "test_wasm32_simd128_i8x16_ge"),
            (test_wasm32_simd128_u8x16_ge, "test_wasm32_simd128_u8x16_ge"),
            (test_wasm32_simd128_i16x8_eq, "test_wasm32_simd128_i16x8_eq"),
            (test_wasm32_simd128_i16x8_ne, "test_wasm32_simd128_i16x8_ne"),
            (test_wasm32_simd128_i16x8_lt, "test_wasm32_simd128_i16x8_lt"),
            (test_wasm32_simd128_u16x8_lt, "test_wasm32_simd128_u16x8_lt"),
            (test_wasm32_simd128_i16x8_gt, "test_wasm32_simd128_i16x8_gt"),
            (test_wasm32_simd128_u16x8_gt, "test_wasm32_simd128_u16x8_gt"),
            (test_wasm32_simd128_i16x8_le, "test_wasm32_simd128_i16x8_le"),
            (test_wasm32_simd128_u16x8_le, "test_wasm32_simd128_u16x8_le"),
            (test_wasm32_simd128_i16x8_ge, "test_wasm32_simd128_i16x8_ge"),
            (test_wasm32_simd128_u16x8_ge, "test_wasm32_simd128_u16x8_ge"),
            (test_wasm32_simd128_i32x4_eq, "test_wasm32_simd128_i32x4_eq"),
            (test_wasm32_simd128_i32x4_ne, "test_wasm32_simd128_i32x4_ne"),
            (test_wasm32_simd128_i32x4_lt, "test_wasm32_simd128_i32x4_lt"),
            (test_wasm32_simd128_u32x4_lt, "test_wasm32_simd128_u32x4_lt"),
            (test_wasm32_simd128_i32x4_gt, "test_wasm32_simd128_i32x4_gt"),
            (test_wasm32_simd128_u32x4_gt, "test_wasm32_simd128_u32x4_gt"),
            (test_wasm32_simd128_i32x4_le, "test_wasm32_simd128_i32x4_le"),
            (test_wasm32_simd128_u32x4_le, "test_wasm32_simd128_u32x4_le"),
            (test_wasm32_simd128_i32x4_ge, "test_wasm32_simd128_i32x4_ge"),
            (test_wasm32_simd128_u32x4_ge, "test_wasm32_simd128_u32x4_ge"),
            (test_wasm32_simd128_i64x2_eq, "test_wasm32_simd128_i64x2_eq"),
            (test_wasm32_simd128_i64x2_ne, "test_wasm32_simd128_i64x2_ne"),
            (test_wasm32_simd128_i64x2_lt, "test_wasm32_simd128_i64x2_lt"),
            (test_wasm32_simd128_i64x2_gt, "test_wasm32_simd128_i64x2_gt"),
            (test_wasm32_simd128_i64x2_le, "test_wasm32_simd128_i64x2_le"),
            (test_wasm32_simd128_i64x2_ge, "test_wasm32_simd128_i64x2_ge"),
            (test_wasm32_simd128_f32x4_eq, "test_wasm32_simd128_f32x4_eq"),
            (test_wasm32_simd128_f32x4_ne, "test_wasm32_simd128_f32x4_ne"),
            (test_wasm32_simd128_f32x4_lt, "test_wasm32_simd128_f32x4_lt"),
            (test_wasm32_simd128_f32x4_gt, "test_wasm32_simd128_f32x4_gt"),
            (test_wasm32_simd128_f32x4_le, "test_wasm32_simd128_f32x4_le"),
            (test_wasm32_simd128_f32x4_ge, "test_wasm32_simd128_f32x4_ge"),
            (test_wasm32_simd128_f64x2_eq, "test_wasm32_simd128_f64x2_eq"),
            (test_wasm32_simd128_f64x2_ne, "test_wasm32_simd128_f64x2_ne"),
            (test_wasm32_simd128_f64x2_lt, "test_wasm32_simd128_f64x2_lt"),
            (test_wasm32_simd128_f64x2_gt, "test_wasm32_simd128_f64x2_gt"),
            (test_wasm32_simd128_f64x2_le, "test_wasm32_simd128_f64x2_le"),
            (test_wasm32_simd128_f64x2_ge, "test_wasm32_simd128_f64x2_ge"),
            (test_wasm32_simd128_v128_not, "test_wasm32_simd128_v128_not"),
            (test_wasm32_simd128_v128_and, "test_wasm32_simd128_v128_and"),
            (test_wasm32_simd128_v128_andnot, "test_wasm32_simd128_v128_andnot"),
            (test_wasm32_simd128_v128_or, "test_wasm32_simd128_v128_or"),
            (test_wasm32_simd128_v128_xor, "test_wasm32_simd128_v128_xor"),
            (test_wasm32_simd128_v128_bitselect, "test_wasm32_simd128_v128_bitselect"),
            (test_wasm32_simd128_v128_any_true, "test_wasm32_simd128_v128_any_true"),
            (test_wasm32_simd128_i8x16_abs, "test_wasm32_simd128_i8x16_abs"),
            (test_wasm32_simd128_i8x16_neg, "test_wasm32_simd128_i8x16_neg"),
            (test_wasm32_simd128_i8x16_popcnt, "test_wasm32_simd128_i8x16_popcnt"),
            (test_wasm32_simd128_i8x16_all_true, "test_wasm32_simd128_i8x16_all_true"),
            (test_wasm32_simd128_i8x16_bitmask, "test_wasm32_simd128_i8x16_bitmask"),
            (
                test_wasm32_simd128_i8x16_narrow_i16x8,
                "test_wasm32_simd128_i8x16_narrow_i16x8",
            ),
            (
                test_wasm32_simd128_u8x16_narrow_i16x8,
                "test_wasm32_simd128_u8x16_narrow_i16x8",
            ),
            (test_wasm32_simd128_i8x16_shl, "test_wasm32_simd128_i8x16_shl"),
            (test_wasm32_simd128_i8x16_shr, "test_wasm32_simd128_i8x16_shr"),
            (test_wasm32_simd128_u8x16_shr, "test_wasm32_simd128_u8x16_shr"),
            (test_wasm32_simd128_i8x16_add, "test_wasm32_simd128_i8x16_add"),
            (test_wasm32_simd128_i8x16_add_sat, "test_wasm32_simd128_i8x16_add_sat"),
            (test_wasm32_simd128_u8x16_add_sat, "test_wasm32_simd128_u8x16_add_sat"),
            (test_wasm32_simd128_i8x16_sub, "test_wasm32_simd128_i8x16_sub"),
            (test_wasm32_simd128_i8x16_sub_sat, "test_wasm32_simd128_i8x16_sub_sat"),
            (test_wasm32_simd128_u8x16_sub_sat, "test_wasm32_simd128_u8x16_sub_sat"),
            (test_wasm32_simd128_i8x16_min, "test_wasm32_simd128_i8x16_min"),
            (test_wasm32_simd128_u8x16_min, "test_wasm32_simd128_u8x16_min"),
            (test_wasm32_simd128_i8x16_max, "test_wasm32_simd128_i8x16_max"),
            (test_wasm32_simd128_u8x16_max, "test_wasm32_simd128_u8x16_max"),
            (test_wasm32_simd128_u8x16_avgr, "test_wasm32_simd128_u8x16_avgr"),
            (
                test_wasm32_simd128_i16x8_extadd_pairwise_i8x16,
                "test_wasm32_simd128_i16x8_extadd_pairwise_i8x16",
            ),
            (
                test_wasm32_simd128_i16x8_extadd_pairwise_u8x16,
                "test_wasm32_simd128_i16x8_extadd_pairwise_u8x16",
            ),
            (test_wasm32_simd128_i16x8_abs, "test_wasm32_simd128_i16x8_abs"),
            (test_wasm32_simd128_i16x8_neg, "test_wasm32_simd128_i16x8_neg"),
            (
                test_wasm32_simd128_i16x8_q15mulr_sat,
                "test_wasm32_simd128_i16x8_q15mulr_sat",
            ),
            (test_wasm32_simd128_i16x8_all_true, "test_wasm32_simd128_i16x8_all_true"),
            (test_wasm32_simd128_i16x8_bitmask, "test_wasm32_simd128_i16x8_bitmask"),
            (
                test_wasm32_simd128_i16x8_narrow_i32x4,
                "test_wasm32_simd128_i16x8_narrow_i32x4",
            ),
            (
                test_wasm32_simd128_u16x8_narrow_i32x4,
                "test_wasm32_simd128_u16x8_narrow_i32x4",
            ),
            (
                test_wasm32_simd128_i16x8_extend_low_i8x16,
                "test_wasm32_simd128_i16x8_extend_low_i8x16",
            ),
            (
                test_wasm32_simd128_i16x8_extend_high_i8x16,
                "test_wasm32_simd128_i16x8_extend_high_i8x16",
            ),
            (
                test_wasm32_simd128_i16x8_extend_low_u8x16,
                "test_wasm32_simd128_i16x8_extend_low_u8x16",
            ),
            (
                test_wasm32_simd128_i16x8_extend_high_u8x16,
                "test_wasm32_simd128_i16x8_extend_high_u8x16",
            ),
            (test_wasm32_simd128_i16x8_shl, "test_wasm32_simd128_i16x8_shl"),
            (test_wasm32_simd128_i16x8_shr, "test_wasm32_simd128_i16x8_shr"),
            (test_wasm32_simd128_u16x8_shr, "test_wasm32_simd128_u16x8_shr"),
            (test_wasm32_simd128_i16x8_add, "test_wasm32_simd128_i16x8_add"),
            (test_wasm32_simd128_i16x8_add_sat, "test_wasm32_simd128_i16x8_add_sat"),
            (test_wasm32_simd128_u16x8_add_sat, "test_wasm32_simd128_u16x8_add_sat"),
            (test_wasm32_simd128_i16x8_sub, "test_wasm32_simd128_i16x8_sub"),
            (test_wasm32_simd128_i16x8_sub_sat, "test_wasm32_simd128_i16x8_sub_sat"),
            (test_wasm32_simd128_u16x8_sub_sat, "test_wasm32_simd128_u16x8_sub_sat"),
            (test_wasm32_simd128_i16x8_mul, "test_wasm32_simd128_i16x8_mul"),
            (test_wasm32_simd128_i16x8_min, "test_wasm32_simd128_i16x8_min"),
            (test_wasm32_simd128_u16x8_min, "test_wasm32_simd128_u16x8_min"),
            (test_wasm32_simd128_i16x8_max, "test_wasm32_simd128_i16x8_max"),
            (test_wasm32_simd128_u16x8_max, "test_wasm32_simd128_u16x8_max"),
            (test_wasm32_simd128_u16x8_avgr, "test_wasm32_simd128_u16x8_avgr"),
            (
                test_wasm32_simd128_i16x8_extmul_low_i8x16,
                "test_wasm32_simd128_i16x8_extmul_low_i8x16",
            ),
            (
                test_wasm32_simd128_i16x8_extmul_high_i8x16,
                "test_wasm32_simd128_i16x8_extmul_high_i8x16",
            ),
            (
                test_wasm32_simd128_i16x8_extmul_low_u8x16,
                "test_wasm32_simd128_i16x8_extmul_low_u8x16",
            ),
            (
                test_wasm32_simd128_i16x8_extmul_high_u8x16,
                "test_wasm32_simd128_i16x8_extmul_high_u8x16",
            ),
            (
                test_wasm32_simd128_i32x4_extadd_pairwise_i16x8,
                "test_wasm32_simd128_i32x4_extadd_pairwise_i16x8",
            ),
            (
                test_wasm32_simd128_i32x4_extadd_pairwise_u16x8,
                "test_wasm32_simd128_i32x4_extadd_pairwise_u16x8",
            ),
            (test_wasm32_simd128_i32x4_abs, "test_wasm32_simd128_i32x4_abs"),
            (test_wasm32_simd128_i32x4_neg, "test_wasm32_simd128_i32x4_neg"),
            (test_wasm32_simd128_i32x4_all_true, "test_wasm32_simd128_i32x4_all_true"),
            (test_wasm32_simd128_i32x4_bitmask, "test_wasm32_simd128_i32x4_bitmask"),
            (
                test_wasm32_simd128_i32x4_extend_low_i16x8,
                "test_wasm32_simd128_i32x4_extend_low_i16x8",
            ),
            (
                test_wasm32_simd128_i32x4_extend_high_i16x8,
                "test_wasm32_simd128_i32x4_extend_high_i16x8",
            ),
            (
                test_wasm32_simd128_i32x4_extend_low_u16x8,
                "test_wasm32_simd128_i32x4_extend_low_u16x8",
            ),
            (
                test_wasm32_simd128_i32x4_extend_high_u16x8,
                "test_wasm32_simd128_i32x4_extend_high_u16x8",
            ),
            (test_wasm32_simd128_i32x4_shl, "test_wasm32_simd128_i32x4_shl"),
            (test_wasm32_simd128_i32x4_shr, "test_wasm32_simd128_i32x4_shr"),
            (test_wasm32_simd128_u32x4_shr, "test_wasm32_simd128_u32x4_shr"),
            (test_wasm32_simd128_i32x4_add, "test_wasm32_simd128_i32x4_add"),
            (test_wasm32_simd128_i32x4_sub, "test_wasm32_simd128_i32x4_sub"),
            (test_wasm32_simd128_i32x4_mul, "test_wasm32_simd128_i32x4_mul"),
            (test_wasm32_simd128_i32x4_min, "test_wasm32_simd128_i32x4_min"),
            (test_wasm32_simd128_u32x4_min, "test_wasm32_simd128_u32x4_min"),
            (test_wasm32_simd128_i32x4_max, "test_wasm32_simd128_i32x4_max"),
            (test_wasm32_simd128_u32x4_max, "test_wasm32_simd128_u32x4_max"),
            (
                test_wasm32_simd128_i32x4_dot_i16x8,
                "test_wasm32_simd128_i32x4_dot_i16x8",
            ),
            (
                test_wasm32_simd128_i32x4_extmul_low_i16x8,
                "test_wasm32_simd128_i32x4_extmul_low_i16x8",
            ),
            (
                test_wasm32_simd128_i32x4_extmul_high_i16x8,
                "test_wasm32_simd128_i32x4_extmul_high_i16x8",
            ),
            (
                test_wasm32_simd128_i32x4_extmul_low_u16x8,
                "test_wasm32_simd128_i32x4_extmul_low_u16x8",
            ),
            (
                test_wasm32_simd128_i32x4_extmul_high_u16x8,
                "test_wasm32_simd128_i32x4_extmul_high_u16x8",
            ),
            (test_wasm32_simd128_i64x2_abs, "test_wasm32_simd128_i64x2_abs"),
            (test_wasm32_simd128_i64x2_neg, "test_wasm32_simd128_i64x2_neg"),
            (test_wasm32_simd128_i64x2_all_true, "test_wasm32_simd128_i64x2_all_true"),
            (test_wasm32_simd128_i64x2_bitmask, "test_wasm32_simd128_i64x2_bitmask"),
            (
                test_wasm32_simd128_i64x2_extend_low_i32x4,
                "test_wasm32_simd128_i64x2_extend_low_i32x4",
            ),
            (
                test_wasm32_simd128_i64x2_extend_high_i32x4,
                "test_wasm32_simd128_i64x2_extend_high_i32x4",
            ),
            (
                test_wasm32_simd128_i64x2_extend_low_u32x4,
                "test_wasm32_simd128_i64x2_extend_low_u32x4",
            ),
            (
                test_wasm32_simd128_i64x2_extend_high_u32x4,
                "test_wasm32_simd128_i64x2_extend_high_u32x4",
            ),
            (test_wasm32_simd128_i64x2_shl, "test_wasm32_simd128_i64x2_shl"),
            (test_wasm32_simd128_i64x2_shr, "test_wasm32_simd128_i64x2_shr"),
            (test_wasm32_simd128_u64x2_shr, "test_wasm32_simd128_u64x2_shr"),
            (test_wasm32_simd128_i64x2_add, "test_wasm32_simd128_i64x2_add"),
            (test_wasm32_simd128_i64x2_sub, "test_wasm32_simd128_i64x2_sub"),
            (test_wasm32_simd128_i64x2_mul, "test_wasm32_simd128_i64x2_mul"),
            (
                test_wasm32_simd128_i64x2_extmul_low_i32x4,
                "test_wasm32_simd128_i64x2_extmul_low_i32x4",
            ),
            (
                test_wasm32_simd128_i64x2_extmul_high_i32x4,
                "test_wasm32_simd128_i64x2_extmul_high_i32x4",
            ),
            (
                test_wasm32_simd128_i64x2_extmul_low_u32x4,
                "test_wasm32_simd128_i64x2_extmul_low_u32x4",
            ),
            (
                test_wasm32_simd128_i64x2_extmul_high_u32x4,
                "test_wasm32_simd128_i64x2_extmul_high_u32x4",
            ),
            (test_wasm32_simd128_f32x4_ceil, "test_wasm32_simd128_f32x4_ceil"),
            (test_wasm32_simd128_f32x4_floor, "test_wasm32_simd128_f32x4_floor"),
            (test_wasm32_simd128_f32x4_trunc, "test_wasm32_simd128_f32x4_trunc"),
            (test_wasm32_simd128_f32x4_nearest, "test_wasm32_simd128_f32x4_nearest"),
            (test_wasm32_simd128_f32x4_abs, "test_wasm32_simd128_f32x4_abs"),
            (test_wasm32_simd128_f32x4_neg, "test_wasm32_simd128_f32x4_neg"),
            (test_wasm32_simd128_f32x4_sqrt, "test_wasm32_simd128_f32x4_sqrt"),
            (test_wasm32_simd128_f32x4_add, "test_wasm32_simd128_f32x4_add"),
            (test_wasm32_simd128_f32x4_sub, "test_wasm32_simd128_f32x4_sub"),
            (test_wasm32_simd128_f32x4_mul, "test_wasm32_simd128_f32x4_mul"),
            (test_wasm32_simd128_f32x4_div, "test_wasm32_simd128_f32x4_div"),
            (test_wasm32_simd128_f32x4_min, "test_wasm32_simd128_f32x4_min"),
            (test_wasm32_simd128_f32x4_max, "test_wasm32_simd128_f32x4_max"),
            (test_wasm32_simd128_f32x4_pmin, "test_wasm32_simd128_f32x4_pmin"),
            (test_wasm32_simd128_f32x4_pmax, "test_wasm32_simd128_f32x4_pmax"),
            (test_wasm32_simd128_f64x2_ceil, "test_wasm32_simd128_f64x2_ceil"),
            (test_wasm32_simd128_f64x2_floor, "test_wasm32_simd128_f64x2_floor"),
            (test_wasm32_simd128_f64x2_trunc, "test_wasm32_simd128_f64x2_trunc"),
            (test_wasm32_simd128_f64x2_nearest, "test_wasm32_simd128_f64x2_nearest"),
            (test_wasm32_simd128_f64x2_abs, "test_wasm32_simd128_f64x2_abs"),
            (test_wasm32_simd128_f64x2_neg, "test_wasm32_simd128_f64x2_neg"),
            (test_wasm32_simd128_f64x2_sqrt, "test_wasm32_simd128_f64x2_sqrt"),
            (test_wasm32_simd128_f64x2_add, "test_wasm32_simd128_f64x2_add"),
            (test_wasm32_simd128_f64x2_sub, "test_wasm32_simd128_f64x2_sub"),
            (test_wasm32_simd128_f64x2_mul, "test_wasm32_simd128_f64x2_mul"),
            (test_wasm32_simd128_f64x2_div, "test_wasm32_simd128_f64x2_div"),
            (test_wasm32_simd128_f64x2_min, "test_wasm32_simd128_f64x2_min"),
            (test_wasm32_simd128_f64x2_max, "test_wasm32_simd128_f64x2_max"),
            (test_wasm32_simd128_f64x2_pmin, "test_wasm32_simd128_f64x2_pmin"),
            (test_wasm32_simd128_f64x2_pmax, "test_wasm32_simd128_f64x2_pmax"),
            (
                test_wasm32_simd128_i32x4_trunc_sat_f32x4,
                "test_wasm32_simd128_i32x4_trunc_sat_f32x4",
            ),
            (
                test_wasm32_simd128_u32x4_trunc_sat_f32x4,
                "test_wasm32_simd128_u32x4_trunc_sat_f32x4",
            ),
            (
                test_wasm32_simd128_f32x4_convert_i32x4,
                "test_wasm32_simd128_f32x4_convert_i32x4",
            ),
            (
                test_wasm32_simd128_f32x4_convert_u32x4,
                "test_wasm32_simd128_f32x4_convert_u32x4",
            ),
            (
                test_wasm32_simd128_i32x4_trunc_sat_f64x2_zero,
                "test_wasm32_simd128_i32x4_trunc_sat_f64x2_zero",
            ),
            (
                test_wasm32_simd128_u32x4_trunc_sat_f64x2_zero,
                "test_wasm32_simd128_u32x4_trunc_sat_f64x2_zero",
            ),
            (
                test_wasm32_simd128_f64x2_convert_low_i32x4,
                "test_wasm32_simd128_f64x2_convert_low_i32x4",
            ),
            (
                test_wasm32_simd128_f64x2_convert_low_u32x4,
                "test_wasm32_simd128_f64x2_convert_low_u32x4",
            ),
            (
                test_wasm32_simd128_f32x4_demote_f64x2_zero,
                "test_wasm32_simd128_f32x4_demote_f64x2_zero",
            ),
            (
                test_wasm32_simd128_f64x2_promote_low_f32x4,
                "test_wasm32_simd128_f64x2_promote_low_f32x4",
            ),
        ]
    }
}
