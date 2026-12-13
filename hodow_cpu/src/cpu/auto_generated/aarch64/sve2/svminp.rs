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
fn test_aarch64_sve2_svminp_f32_m_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svfloat32_t_to_f32_array(svminp_f32_m(
            create_svbool_t(),
            create_svfloat32_t_from(2.0f32),
            create_svfloat32_t_from(3.0f32),
        ));
        check_float_array_equality(&result, &[3.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_f32_m(create_svbool_t(), create_svfloat32_t_from(2.0f32), create_svfloat32_t_from(3.0f32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_f32_m(
                create_svbool_t(),
                create_random_svfloat32_t(),
                create_random_svfloat32_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_f32_m() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_f32_m_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_f32_x_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svfloat32_t_to_f32_array(svminp_f32_x(
            create_svbool_t(),
            create_svfloat32_t_from(2.0f32),
            create_svfloat32_t_from(3.0f32),
        ));
        check_float_array_equality(&result, &[3.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_f32_x(create_svbool_t(), create_svfloat32_t_from(2.0f32), create_svfloat32_t_from(3.0f32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_f32_x(
                create_svbool_t(),
                create_random_svfloat32_t(),
                create_random_svfloat32_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_f32_x() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_f32_x_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_f64_m_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svfloat64_t_to_f64_array(svminp_f64_m(
            create_svbool_t(),
            create_svfloat64_t_from(2.0f64),
            create_svfloat64_t_from(3.0f64),
        ));
        check_float_array_equality(&result, &[3.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_f64_m(create_svbool_t(), create_svfloat64_t_from(2.0f64), create_svfloat64_t_from(3.0f64))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_f64_m(
                create_svbool_t(),
                create_random_svfloat64_t(),
                create_random_svfloat64_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_f64_m() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_f64_m_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_f64_x_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svfloat64_t_to_f64_array(svminp_f64_x(
            create_svbool_t(),
            create_svfloat64_t_from(2.0f64),
            create_svfloat64_t_from(3.0f64),
        ));
        check_float_array_equality(&result, &[3.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_f64_x(create_svbool_t(), create_svfloat64_t_from(2.0f64), create_svfloat64_t_from(3.0f64))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_f64_x(
                create_svbool_t(),
                create_random_svfloat64_t(),
                create_random_svfloat64_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_f64_x() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_f64_x_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_s8_m_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint8_t_to_i8_array(svminp_s8_m(
            create_svbool_t(),
            create_svint8_t_from(2i8),
            create_svint8_t_from(3i8),
        ));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_s8_m(create_svbool_t(), create_svint8_t_from(2i8), create_svint8_t_from(3i8))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_s8_m(create_svbool_t(), create_random_svint8_t(), create_random_svint8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_s8_m() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_s8_m_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_s8_x_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint8_t_to_i8_array(svminp_s8_x(
            create_svbool_t(),
            create_svint8_t_from(2i8),
            create_svint8_t_from(3i8),
        ));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_s8_x(create_svbool_t(), create_svint8_t_from(2i8), create_svint8_t_from(3i8))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_s8_x(create_svbool_t(), create_random_svint8_t(), create_random_svint8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_s8_x() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_s8_x_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_s16_m_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint16_t_to_i16_array(svminp_s16_m(
            create_svbool_t(),
            create_svint16_t_from(2i16),
            create_svint16_t_from(3i16),
        ));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_s16_m(create_svbool_t(), create_svint16_t_from(2i16), create_svint16_t_from(3i16))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_s16_m(create_svbool_t(), create_random_svint16_t(), create_random_svint16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_s16_m() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_s16_m_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_s16_x_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint16_t_to_i16_array(svminp_s16_x(
            create_svbool_t(),
            create_svint16_t_from(2i16),
            create_svint16_t_from(3i16),
        ));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_s16_x(create_svbool_t(), create_svint16_t_from(2i16), create_svint16_t_from(3i16))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_s16_x(create_svbool_t(), create_random_svint16_t(), create_random_svint16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_s16_x() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_s16_x_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_s32_m_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint32_t_to_i32_array(svminp_s32_m(
            create_svbool_t(),
            create_svint32_t_from(2i32),
            create_svint32_t_from(3i32),
        ));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_s32_m(create_svbool_t(), create_svint32_t_from(2i32), create_svint32_t_from(3i32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_s32_m(create_svbool_t(), create_random_svint32_t(), create_random_svint32_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_s32_m() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_s32_m_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_s32_x_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint32_t_to_i32_array(svminp_s32_x(
            create_svbool_t(),
            create_svint32_t_from(2i32),
            create_svint32_t_from(3i32),
        ));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_s32_x(create_svbool_t(), create_svint32_t_from(2i32), create_svint32_t_from(3i32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_s32_x(create_svbool_t(), create_random_svint32_t(), create_random_svint32_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_s32_x() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_s32_x_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_s64_m_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint64_t_to_i64_array(svminp_s64_m(
            create_svbool_t(),
            create_svint64_t_from(2i64),
            create_svint64_t_from(3i64),
        ));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_s64_m(create_svbool_t(), create_svint64_t_from(2i64), create_svint64_t_from(3i64))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_s64_m(create_svbool_t(), create_random_svint64_t(), create_random_svint64_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_s64_m() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_s64_m_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_s64_x_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint64_t_to_i64_array(svminp_s64_x(
            create_svbool_t(),
            create_svint64_t_from(2i64),
            create_svint64_t_from(3i64),
        ));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_s64_x(create_svbool_t(), create_svint64_t_from(2i64), create_svint64_t_from(3i64))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_s64_x(create_svbool_t(), create_random_svint64_t(), create_random_svint64_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_s64_x() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_s64_x_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_u8_m_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint8_t_to_u8_array(svminp_u8_m(
            create_svbool_t(),
            create_svuint8_t_from(2u8),
            create_svuint8_t_from(3u8),
        ));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_u8_m(create_svbool_t(), create_svuint8_t_from(2u8), create_svuint8_t_from(3u8))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_u8_m(create_svbool_t(), create_random_svuint8_t(), create_random_svuint8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_u8_m() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_u8_m_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_u8_x_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint8_t_to_u8_array(svminp_u8_x(
            create_svbool_t(),
            create_svuint8_t_from(2u8),
            create_svuint8_t_from(3u8),
        ));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_u8_x(create_svbool_t(), create_svuint8_t_from(2u8), create_svuint8_t_from(3u8))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_u8_x(create_svbool_t(), create_random_svuint8_t(), create_random_svuint8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_u8_x() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_u8_x_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_u16_m_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint16_t_to_u16_array(svminp_u16_m(
            create_svbool_t(),
            create_svuint16_t_from(2u16),
            create_svuint16_t_from(3u16),
        ));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_u16_m(create_svbool_t(), create_svuint16_t_from(2u16), create_svuint16_t_from(3u16))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_u16_m(
                create_svbool_t(),
                create_random_svuint16_t(),
                create_random_svuint16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_u16_m() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_u16_m_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_u16_x_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint16_t_to_u16_array(svminp_u16_x(
            create_svbool_t(),
            create_svuint16_t_from(2u16),
            create_svuint16_t_from(3u16),
        ));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_u16_x(create_svbool_t(), create_svuint16_t_from(2u16), create_svuint16_t_from(3u16))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_u16_x(
                create_svbool_t(),
                create_random_svuint16_t(),
                create_random_svuint16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_u16_x() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_u16_x_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_u32_m_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint32_t_to_u32_array(svminp_u32_m(
            create_svbool_t(),
            create_svuint32_t_from(2u32),
            create_svuint32_t_from(3u32),
        ));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_u32_m(create_svbool_t(), create_svuint32_t_from(2u32), create_svuint32_t_from(3u32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_u32_m(
                create_svbool_t(),
                create_random_svuint32_t(),
                create_random_svuint32_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_u32_m() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_u32_m_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_u32_x_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint32_t_to_u32_array(svminp_u32_x(
            create_svbool_t(),
            create_svuint32_t_from(2u32),
            create_svuint32_t_from(3u32),
        ));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_u32_x(create_svbool_t(), create_svuint32_t_from(2u32), create_svuint32_t_from(3u32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_u32_x(
                create_svbool_t(),
                create_random_svuint32_t(),
                create_random_svuint32_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_u32_x() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_u32_x_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_u64_m_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint64_t_to_u64_array(svminp_u64_m(
            create_svbool_t(),
            create_svuint64_t_from(2u64),
            create_svuint64_t_from(3u64),
        ));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_u64_m(create_svbool_t(), create_svuint64_t_from(2u64), create_svuint64_t_from(3u64))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_u64_m(
                create_svbool_t(),
                create_random_svuint64_t(),
                create_random_svuint64_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_u64_m() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_u64_m_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svminp_u64_x_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint64_t_to_u64_array(svminp_u64_x(
            create_svbool_t(),
            create_svuint64_t_from(2u64),
            create_svuint64_t_from(3u64),
        ));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svminp_u64_x(create_svbool_t(), create_svuint64_t_from(2u64), create_svuint64_t_from(3u64))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svminp_u64_x(
                create_svbool_t(),
                create_random_svuint64_t(),
                create_random_svuint64_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svminp_u64_x() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svminp_u64_x_impl() }
}
