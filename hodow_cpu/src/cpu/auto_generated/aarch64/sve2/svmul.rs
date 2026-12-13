use std::arch::aarch64::*;

#[allow(unused_imports)]
use crate::cpu::Verdict;
#[allow(unused_imports)]
use crate::cpu::common::arm::*;
#[allow(unused_imports)]
use crate::cpu::common::sve::*;
#[allow(unused_imports)]
use crate::cpu::common::{check_array_equality, check_float_array_equality, check_float_equality, check_int_equality};

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_f32_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svfloat32_t_to_f32_array(svmul_lane_f32::<0>(
            create_svfloat32_t_from(1.0f32),
            create_svfloat32_t_from(2.0f32),
        ));
        check_float_array_equality(&result, &[2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_f32::<0>(create_svfloat32_t_from(1.0f32), create_svfloat32_t_from(2.0f32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_f32::<0>(create_random_svfloat32_t(), create_random_svfloat32_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_f32() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_f32_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_f32_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svfloat32_t_to_f32_array(svmul_lane_f32::<1>(
            create_svfloat32_t_from(1.0f32),
            create_svfloat32_t_from(2.0f32),
        ));
        check_float_array_equality(&result, &[2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_f32::<1>(create_svfloat32_t_from(1.0f32), create_svfloat32_t_from(2.0f32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_f32::<1>(create_random_svfloat32_t(), create_random_svfloat32_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_f32_imm_1() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_f32_imm_1_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_f32_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svfloat32_t_to_f32_array(svmul_lane_f32::<3>(
            create_svfloat32_t_from(1.0f32),
            create_svfloat32_t_from(2.0f32),
        ));
        check_float_array_equality(&result, &[2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_f32::<3>(create_svfloat32_t_from(1.0f32), create_svfloat32_t_from(2.0f32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_f32::<3>(create_random_svfloat32_t(), create_random_svfloat32_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_f32_imm_3() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_f32_imm_3_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_f64_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svfloat64_t_to_f64_array(svmul_lane_f64::<0>(
            create_svfloat64_t_from(1.0f64),
            create_svfloat64_t_from(2.0f64),
        ));
        check_float_array_equality(&result, &[2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_f64::<0>(create_svfloat64_t_from(1.0f64), create_svfloat64_t_from(2.0f64))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_f64::<0>(create_random_svfloat64_t(), create_random_svfloat64_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_f64() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_f64_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_f64_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svfloat64_t_to_f64_array(svmul_lane_f64::<1>(
            create_svfloat64_t_from(1.0f64),
            create_svfloat64_t_from(2.0f64),
        ));
        check_float_array_equality(&result, &[2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_f64::<1>(create_svfloat64_t_from(1.0f64), create_svfloat64_t_from(2.0f64))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_f64::<1>(create_random_svfloat64_t(), create_random_svfloat64_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_f64_imm_1() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_f64_imm_1_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_s16_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint16_t_to_i16_array(svmul_lane_s16::<0>(
            create_svint16_t_from(1i16),
            create_svint16_t_from(2i16),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_s16::<0>(create_svint16_t_from(1i16), create_svint16_t_from(2i16))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_s16::<0>(create_random_svint16_t(), create_random_svint16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_s16() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_s16_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_s16_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint16_t_to_i16_array(svmul_lane_s16::<1>(
            create_svint16_t_from(1i16),
            create_svint16_t_from(2i16),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_s16::<1>(create_svint16_t_from(1i16), create_svint16_t_from(2i16))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_s16::<1>(create_random_svint16_t(), create_random_svint16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_s16_imm_1() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_s16_imm_1_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_s16_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint16_t_to_i16_array(svmul_lane_s16::<7>(
            create_svint16_t_from(1i16),
            create_svint16_t_from(2i16),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_s16::<7>(create_svint16_t_from(1i16), create_svint16_t_from(2i16))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_s16::<7>(create_random_svint16_t(), create_random_svint16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_s16_imm_7() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_s16_imm_7_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_s16_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint16_t_to_i16_array(svmul_lane_s16::<3>(
            create_svint16_t_from(1i16),
            create_svint16_t_from(2i16),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_s16::<3>(create_svint16_t_from(1i16), create_svint16_t_from(2i16))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_s16::<3>(create_random_svint16_t(), create_random_svint16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_s16_imm_3() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_s16_imm_3_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_s32_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint32_t_to_i32_array(svmul_lane_s32::<0>(
            create_svint32_t_from(1i32),
            create_svint32_t_from(2i32),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_s32::<0>(create_svint32_t_from(1i32), create_svint32_t_from(2i32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_s32::<0>(create_random_svint32_t(), create_random_svint32_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_s32() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_s32_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_s32_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint32_t_to_i32_array(svmul_lane_s32::<1>(
            create_svint32_t_from(1i32),
            create_svint32_t_from(2i32),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_s32::<1>(create_svint32_t_from(1i32), create_svint32_t_from(2i32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_s32::<1>(create_random_svint32_t(), create_random_svint32_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_s32_imm_1() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_s32_imm_1_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_s32_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint32_t_to_i32_array(svmul_lane_s32::<3>(
            create_svint32_t_from(1i32),
            create_svint32_t_from(2i32),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_s32::<3>(create_svint32_t_from(1i32), create_svint32_t_from(2i32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_s32::<3>(create_random_svint32_t(), create_random_svint32_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_s32_imm_3() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_s32_imm_3_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_s64_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint64_t_to_i64_array(svmul_lane_s64::<0>(
            create_svint64_t_from(1i64),
            create_svint64_t_from(2i64),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_s64::<0>(create_svint64_t_from(1i64), create_svint64_t_from(2i64))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_s64::<0>(create_random_svint64_t(), create_random_svint64_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_s64() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_s64_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_s64_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint64_t_to_i64_array(svmul_lane_s64::<1>(
            create_svint64_t_from(1i64),
            create_svint64_t_from(2i64),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_s64::<1>(create_svint64_t_from(1i64), create_svint64_t_from(2i64))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_s64::<1>(create_random_svint64_t(), create_random_svint64_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_s64_imm_1() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_s64_imm_1_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_u16_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint16_t_to_u16_array(svmul_lane_u16::<0>(
            create_svuint16_t_from(1u16),
            create_svuint16_t_from(2u16),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_u16::<0>(create_svuint16_t_from(1u16), create_svuint16_t_from(2u16))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_u16::<0>(create_random_svuint16_t(), create_random_svuint16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_u16() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_u16_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_u16_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint16_t_to_u16_array(svmul_lane_u16::<1>(
            create_svuint16_t_from(1u16),
            create_svuint16_t_from(2u16),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_u16::<1>(create_svuint16_t_from(1u16), create_svuint16_t_from(2u16))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_u16::<1>(create_random_svuint16_t(), create_random_svuint16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_u16_imm_1() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_u16_imm_1_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_u16_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint16_t_to_u16_array(svmul_lane_u16::<7>(
            create_svuint16_t_from(1u16),
            create_svuint16_t_from(2u16),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_u16::<7>(create_svuint16_t_from(1u16), create_svuint16_t_from(2u16))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_u16::<7>(create_random_svuint16_t(), create_random_svuint16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_u16_imm_7() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_u16_imm_7_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_u16_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint16_t_to_u16_array(svmul_lane_u16::<3>(
            create_svuint16_t_from(1u16),
            create_svuint16_t_from(2u16),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_u16::<3>(create_svuint16_t_from(1u16), create_svuint16_t_from(2u16))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_u16::<3>(create_random_svuint16_t(), create_random_svuint16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_u16_imm_3() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_u16_imm_3_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_u32_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint32_t_to_u32_array(svmul_lane_u32::<0>(
            create_svuint32_t_from(1u32),
            create_svuint32_t_from(2u32),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_u32::<0>(create_svuint32_t_from(1u32), create_svuint32_t_from(2u32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_u32::<0>(create_random_svuint32_t(), create_random_svuint32_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_u32() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_u32_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_u32_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint32_t_to_u32_array(svmul_lane_u32::<1>(
            create_svuint32_t_from(1u32),
            create_svuint32_t_from(2u32),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_u32::<1>(create_svuint32_t_from(1u32), create_svuint32_t_from(2u32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_u32::<1>(create_random_svuint32_t(), create_random_svuint32_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_u32_imm_1() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_u32_imm_1_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_u32_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint32_t_to_u32_array(svmul_lane_u32::<3>(
            create_svuint32_t_from(1u32),
            create_svuint32_t_from(2u32),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_u32::<3>(create_svuint32_t_from(1u32), create_svuint32_t_from(2u32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_u32::<3>(create_random_svuint32_t(), create_random_svuint32_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_u32_imm_3() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_u32_imm_3_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_u64_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint64_t_to_u64_array(svmul_lane_u64::<0>(
            create_svuint64_t_from(1u64),
            create_svuint64_t_from(2u64),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_u64::<0>(create_svuint64_t_from(1u64), create_svuint64_t_from(2u64))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_u64::<0>(create_random_svuint64_t(), create_random_svuint64_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_u64() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_u64_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svmul_lane_u64_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint64_t_to_u64_array(svmul_lane_u64::<1>(
            create_svuint64_t_from(1u64),
            create_svuint64_t_from(2u64),
        ));
        check_array_equality(&result, &[2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svmul_lane_u64::<1>(create_svuint64_t_from(1u64), create_svuint64_t_from(2u64))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svmul_lane_u64::<1>(create_random_svuint64_t(), create_random_svuint64_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svmul_lane_u64_imm_1() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svmul_lane_u64_imm_1_impl() }
}
