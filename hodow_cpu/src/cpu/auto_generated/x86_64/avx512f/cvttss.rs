use std::arch::x86_64::*;

#[allow(unused_imports)]
use crate::cpu::Verdict;
#[allow(unused_imports)]
use crate::cpu::common::x86::*;
#[allow(unused_imports)]
use crate::cpu::common::{check_array_equality, check_float_array_equality, check_float_equality, check_int_equality};

#[target_feature(enable = "avx512f")]
fn test_x86_64_avx512f_mm_cvttss_i64_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cvttss_i64(create__m128_from([1.0, 2.0, 3.0, 4.0]));
        check_int_equality(result, 1)
            .map_err(|e| crate::cpu::with_call(e, "_mm_cvttss_i64(create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvttss_i64(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_64_avx512f_mm_cvttss_i64() -> Result<Verdict, String> {
    unsafe { test_x86_64_avx512f_mm_cvttss_i64_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_64_avx512f_mm_cvttss_i64_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cvttss_i64(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]));
        check_int_equality(result, 0).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvttss_i64(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvttss_i64(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_64_avx512f_mm_cvttss_i64_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_64_avx512f_mm_cvttss_i64_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_64_avx512f_mm_cvttss_i64_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cvttss_i64(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]));
        check_int_equality(result, 100).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvttss_i64(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvttss_i64(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_64_avx512f_mm_cvttss_i64_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_64_avx512f_mm_cvttss_i64_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_64_avx512f_mm_cvttss_i64_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cvttss_i64(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]));
        check_int_equality(result, -9223372036854775808).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvttss_i64(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvttss_i64(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_64_avx512f_mm_cvttss_i64_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_64_avx512f_mm_cvttss_i64_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_64_avx512f_mm_cvttss_i64_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cvttss_i64(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]));
        check_int_equality(result, -9223372036854775808).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvttss_i64(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvttss_i64(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_64_avx512f_mm_cvttss_i64_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_64_avx512f_mm_cvttss_i64_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_64_avx512f_mm_cvttss_i64_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cvttss_i64(create__m128_from([0.0, 0.0, 0.0, 0.0]));
        check_int_equality(result, 0)
            .map_err(|e| crate::cpu::with_call(e, "_mm_cvttss_i64(create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvttss_i64(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_64_avx512f_mm_cvttss_i64_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_64_avx512f_mm_cvttss_i64_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_64_avx512f_mm_cvttss_i64_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cvttss_i64(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]));
        check_int_equality(result, -9223372036854775808).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvttss_i64(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvttss_i64(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_64_avx512f_mm_cvttss_i64_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_64_avx512f_mm_cvttss_i64_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_64_avx512f_mm_cvttss_i64_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cvttss_i64(create__m128_from([
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::MIN_POSITIVE / 2.0,
        ]));
        check_int_equality(result, -9223372036854775808).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvttss_i64(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvttss_i64(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_64_avx512f_mm_cvttss_i64_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_64_avx512f_mm_cvttss_i64_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_64_avx512f_mm_cvttss_u64_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cvttss_u64(create__m128_from([1.0, 2.0, 3.0, 4.0]));
        check_int_equality(result, 1)
            .map_err(|e| crate::cpu::with_call(e, "_mm_cvttss_u64(create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvttss_u64(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_64_avx512f_mm_cvttss_u64() -> Result<Verdict, String> {
    unsafe { test_x86_64_avx512f_mm_cvttss_u64_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_64_avx512f_mm_cvttss_u64_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cvttss_u64(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]));
        check_int_equality(result, 0).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvttss_u64(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvttss_u64(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_64_avx512f_mm_cvttss_u64_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_64_avx512f_mm_cvttss_u64_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_64_avx512f_mm_cvttss_u64_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cvttss_u64(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]));
        check_int_equality(result, 100).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvttss_u64(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvttss_u64(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_64_avx512f_mm_cvttss_u64_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_64_avx512f_mm_cvttss_u64_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_64_avx512f_mm_cvttss_u64_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cvttss_u64(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]));
        check_int_equality(result, 18446744073709551615).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvttss_u64(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvttss_u64(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_64_avx512f_mm_cvttss_u64_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_64_avx512f_mm_cvttss_u64_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_64_avx512f_mm_cvttss_u64_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cvttss_u64(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]));
        check_int_equality(result, 18446744073709551615).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvttss_u64(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvttss_u64(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_64_avx512f_mm_cvttss_u64_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_64_avx512f_mm_cvttss_u64_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_64_avx512f_mm_cvttss_u64_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cvttss_u64(create__m128_from([0.0, 0.0, 0.0, 0.0]));
        check_int_equality(result, 0)
            .map_err(|e| crate::cpu::with_call(e, "_mm_cvttss_u64(create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvttss_u64(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_64_avx512f_mm_cvttss_u64_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_64_avx512f_mm_cvttss_u64_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_64_avx512f_mm_cvttss_u64_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cvttss_u64(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]));
        check_int_equality(result, 18446744073709551615).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvttss_u64(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvttss_u64(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_64_avx512f_mm_cvttss_u64_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_64_avx512f_mm_cvttss_u64_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_64_avx512f_mm_cvttss_u64_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cvttss_u64(create__m128_from([
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::MIN_POSITIVE / 2.0,
        ]));
        check_int_equality(result, 18446744073709551615).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvttss_u64(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvttss_u64(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_64_avx512f_mm_cvttss_u64_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_64_avx512f_mm_cvttss_u64_boundary_mixed_impl() }
}
