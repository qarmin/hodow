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
fn test_aarch64_sve2_svaddwt_s16_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint16_t_to_i16_array(svaddwt_s16(create_svint16_t_from(1i16), create_svint8_t_from(2i8)));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(e, "svaddwt_s16(create_svint16_t_from(1i16), create_svint8_t_from(2i8))")
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svaddwt_s16(create_random_svint16_t(), create_random_svint8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svaddwt_s16() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svaddwt_s16_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svaddwt_n_s16_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint16_t_to_i16_array(svaddwt_n_s16(create_svint16_t_from(1i16), 2i8));
        check_array_equality(&result, &[3])
            .map_err(|e| crate::cpu::with_call(e, "svaddwt_n_s16(create_svint16_t_from(1i16), 2i8)"))?;

        crate::cpu::fuzz(&mut || {
            let _ = svaddwt_n_s16(create_random_svint16_t(), rand::random::<i8>());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svaddwt_n_s16() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svaddwt_n_s16_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svaddwt_s32_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result =
            unpack_svint32_t_to_i32_array(svaddwt_s32(create_svint32_t_from(1i32), create_svint16_t_from(2i16)));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svaddwt_s32(create_svint32_t_from(1i32), create_svint16_t_from(2i16))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svaddwt_s32(create_random_svint32_t(), create_random_svint16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svaddwt_s32() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svaddwt_s32_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svaddwt_n_s32_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint32_t_to_i32_array(svaddwt_n_s32(create_svint32_t_from(1i32), 2i16));
        check_array_equality(&result, &[3])
            .map_err(|e| crate::cpu::with_call(e, "svaddwt_n_s32(create_svint32_t_from(1i32), 2i16)"))?;

        crate::cpu::fuzz(&mut || {
            let _ = svaddwt_n_s32(create_random_svint32_t(), rand::random::<i16>());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svaddwt_n_s32() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svaddwt_n_s32_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svaddwt_s64_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result =
            unpack_svint64_t_to_i64_array(svaddwt_s64(create_svint64_t_from(1i64), create_svint32_t_from(2i32)));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svaddwt_s64(create_svint64_t_from(1i64), create_svint32_t_from(2i32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svaddwt_s64(create_random_svint64_t(), create_random_svint32_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svaddwt_s64() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svaddwt_s64_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svaddwt_n_s64_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svint64_t_to_i64_array(svaddwt_n_s64(create_svint64_t_from(1i64), 2i32));
        check_array_equality(&result, &[3])
            .map_err(|e| crate::cpu::with_call(e, "svaddwt_n_s64(create_svint64_t_from(1i64), 2i32)"))?;

        crate::cpu::fuzz(&mut || {
            let _ = svaddwt_n_s64(create_random_svint64_t(), rand::random::<i32>());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svaddwt_n_s64() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svaddwt_n_s64_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svaddwt_u16_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result =
            unpack_svuint16_t_to_u16_array(svaddwt_u16(create_svuint16_t_from(1u16), create_svuint8_t_from(2u8)));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svaddwt_u16(create_svuint16_t_from(1u16), create_svuint8_t_from(2u8))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svaddwt_u16(create_random_svuint16_t(), create_random_svuint8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svaddwt_u16() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svaddwt_u16_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svaddwt_n_u16_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint16_t_to_u16_array(svaddwt_n_u16(create_svuint16_t_from(1u16), 2u8));
        check_array_equality(&result, &[3])
            .map_err(|e| crate::cpu::with_call(e, "svaddwt_n_u16(create_svuint16_t_from(1u16), 2u8)"))?;

        crate::cpu::fuzz(&mut || {
            let _ = svaddwt_n_u16(create_random_svuint16_t(), rand::random::<u8>());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svaddwt_n_u16() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svaddwt_n_u16_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svaddwt_u32_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result =
            unpack_svuint32_t_to_u32_array(svaddwt_u32(create_svuint32_t_from(1u32), create_svuint16_t_from(2u16)));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svaddwt_u32(create_svuint32_t_from(1u32), create_svuint16_t_from(2u16))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svaddwt_u32(create_random_svuint32_t(), create_random_svuint16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svaddwt_u32() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svaddwt_u32_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svaddwt_n_u32_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint32_t_to_u32_array(svaddwt_n_u32(create_svuint32_t_from(1u32), 2u16));
        check_array_equality(&result, &[3])
            .map_err(|e| crate::cpu::with_call(e, "svaddwt_n_u32(create_svuint32_t_from(1u32), 2u16)"))?;

        crate::cpu::fuzz(&mut || {
            let _ = svaddwt_n_u32(create_random_svuint32_t(), rand::random::<u16>());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svaddwt_n_u32() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svaddwt_n_u32_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svaddwt_u64_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result =
            unpack_svuint64_t_to_u64_array(svaddwt_u64(create_svuint64_t_from(1u64), create_svuint32_t_from(2u32)));
        check_array_equality(&result, &[3]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "svaddwt_u64(create_svuint64_t_from(1u64), create_svuint32_t_from(2u32))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svaddwt_u64(create_random_svuint64_t(), create_random_svuint32_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svaddwt_u64() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svaddwt_u64_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve2_svaddwt_n_u64_impl() -> Result<Verdict, String> {
    if !(std::arch::is_aarch64_feature_detected!("sve")) {
        return Ok(Verdict::Skipped("sve not present"));
    }
    unsafe {
        let result = unpack_svuint64_t_to_u64_array(svaddwt_n_u64(create_svuint64_t_from(1u64), 2u32));
        check_array_equality(&result, &[3])
            .map_err(|e| crate::cpu::with_call(e, "svaddwt_n_u64(create_svuint64_t_from(1u64), 2u32)"))?;

        crate::cpu::fuzz(&mut || {
            let _ = svaddwt_n_u64(create_random_svuint64_t(), rand::random::<u32>());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve2_svaddwt_n_u64() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve2_svaddwt_n_u64_impl() }
}
