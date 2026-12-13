#[cfg(target_arch = "x86")]
use std::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

#[allow(unused_imports)]
use crate::cpu::Verdict;
#[allow(unused_imports)]
use crate::cpu::common::x86::*;
#[allow(unused_imports)]
use crate::cpu::common::{check_array_equality, check_float_array_equality, check_float_equality, check_int_equality};

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_ps_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_ps::<0>(create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_ps::<0>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_ps::<0>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_ps_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_ps::<0>(create__m512_from([
            0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32,
            4.0f32, -5.0f32, 6.0f32, -7.0f32,
        ])));
        check_float_array_equality(&result, &[0.0, -1.0, 2.0, -3.0, 4.0, -5.0, 6.0, -7.0, 0.0, -1.0, 2.0, -3.0, 4.0, -5.0, 6.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_ps::<0>(create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_ps::<0>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_ps_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_ps::<0>(create__m512_from([
            100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32,
            1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32,
        ])));
        check_float_array_equality(&result, &[100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0, 800.0, 900.0, 1000.0, 1100.0, 1200.0, 1300.0, 1400.0, 1500.0, 1600.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_ps::<0>(create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_ps::<0>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_ps_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_ps::<0>(create__m512_from([
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
        ])));
        check_float_array_equality(&result, &[-3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_ps::<0>(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_ps::<0>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_ps_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_ps::<0>(create__m512_from([
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
        ])));
        check_float_array_equality(&result, &[3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_ps::<0>(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_ps::<0>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_ps::<0>(create__m512_from([
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ])));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_ps::<0>(create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_ps::<0>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_ps::<0>(create__m512_from([
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
        ])));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_ps::<0>(create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_ps::<0>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_ps::<0>(create__m512_from([
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::MIN_POSITIVE / 2.0,
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::MIN_POSITIVE / 2.0,
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::MIN_POSITIVE / 2.0,
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::MIN_POSITIVE / 2.0,
        ])));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 0.0, f32::INFINITY, -f32::INFINITY, -0.0, 0.0, f32::INFINITY, -f32::INFINITY, -0.0, 0.0, f32::INFINITY, -f32::INFINITY, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_ps::<0>(create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_ps::<0>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_ps_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_ps::<1>(create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_ps::<1>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_ps::<1>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_ps_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_ps_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_ps_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_ps::<255>(create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_ps::<255>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_ps::<255>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_ps_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_ps_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_ps_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_ps::<31>(create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_ps::<31>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_ps::<31>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_ps_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_ps_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_ps_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_ps::<32>(create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_ps::<32>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_ps::<32>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_ps_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_ps_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_ps_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_ps::<0>(
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        ));
        check_float_array_equality(&result, &[17.0, 2.0, 19.0, 4.0, 21.0, 6.0, 23.0, 8.0, 25.0, 10.0, 27.0, 12.0, 29.0, 14.0, 31.0, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_ps::<0>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__mmask16_from(0b0101010101010101), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_ps::<0>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_ps_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_ps::<0>(
            create__m512_from([
                0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32,
                4.0f32, -5.0f32, 6.0f32, -7.0f32,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32, 10.0f32, 9.0f32, 12.0f32, 7.0f32,
                14.0f32, 5.0f32, 16.0f32, 3.0f32,
            ]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0, 12.0, -3.0, 14.0, -5.0, 16.0, -7.0, 10.0, -1.0, 12.0, -3.0, 14.0, -5.0, 16.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_ps::<0>(create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]), create__mmask16_from(0b0101010101010101), create__m512_from([10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32, 10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_ps::<0>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_ps_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_ps::<0>(
            create__m512_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32,
                1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32, 910.0f32, 1010.0f32,
                1110.0f32, 1210.0f32, 1310.0f32, 1410.0f32, 1510.0f32, 1610.0f32,
            ]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0, 310.0, 400.0, 510.0, 600.0, 710.0, 800.0, 910.0, 1000.0, 1110.0, 1200.0, 1310.0, 1400.0, 1510.0, 1600.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_ps::<0>(create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]), create__mmask16_from(0b0101010101010101), create__m512_from([110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32, 910.0f32, 1010.0f32, 1110.0f32, 1210.0f32, 1310.0f32, 1410.0f32, 1510.0f32, 1610.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_ps::<0>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_ps_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_ps::<0>(
            create__m512_from([
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
            ]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_ps::<0>(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_ps::<0>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_ps_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_ps::<0>(
            create__m512_from([
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
            ]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_ps::<0>(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_ps::<0>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_ps::<0>(
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_ps::<0>(create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__mmask16_from(0b0101010101010101), create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_ps::<0>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_ps::<0>(
            create__m512_from([
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
            ]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_ps::<0>(create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_ps::<0>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_ps::<0>(
            create__m512_from([
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
            ]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39, f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39, f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39, f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_ps::<0>(create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_ps::<0>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_ps_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_ps::<0>(
            create__m512_from([
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
            ]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_ps::<0>(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_ps::<0>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_ps_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_ps_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_ps_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_ps::<0>(
            create__m512_from([
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
            ]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_ps::<0>(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_ps::<0>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_ps_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_ps_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_ps_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_ps::<1>(
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        ));
        check_float_array_equality(&result, &[17.0, 2.0, 19.0, 4.0, 21.0, 6.0, 23.0, 8.0, 25.0, 10.0, 27.0, 12.0, 29.0, 14.0, 31.0, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_ps::<1>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__mmask16_from(0b0101010101010101), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_ps::<1>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_ps_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_ps_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_ps_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_ps::<255>(
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        ));
        check_float_array_equality(&result, &[17.0, 2.0, 19.0, 4.0, 21.0, 6.0, 23.0, 8.0, 25.0, 10.0, 27.0, 12.0, 29.0, 14.0, 31.0, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_ps::<255>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__mmask16_from(0b0101010101010101), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_ps::<255>(
                create_random__m512(),
                create_random__mmask16(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_ps_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_ps_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_ps_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_ps::<31>(
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        ));
        check_float_array_equality(&result, &[17.0, 2.0, 19.0, 4.0, 21.0, 6.0, 23.0, 8.0, 25.0, 10.0, 27.0, 12.0, 29.0, 14.0, 31.0, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_ps::<31>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__mmask16_from(0b0101010101010101), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_ps::<31>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_ps_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_ps_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_ps_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_ps::<32>(
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        ));
        check_float_array_equality(&result, &[17.0, 2.0, 19.0, 4.0, 21.0, 6.0, 23.0, 8.0, 25.0, 10.0, 27.0, 12.0, 29.0, 14.0, 31.0, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_ps::<32>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__mmask16_from(0b0101010101010101), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_ps::<32>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_ps_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_ps_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_ps_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ]);
        let src = create__m512_from([
            17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
        ]);
        let k = create__mmask16_from(0b0101010101010101);
        let masked = unpack__m512_to_f32_array(_mm512_mask_roundscale_ps::<0>(src, k, a));
        let plain = unpack__m512_to_f32_array(_mm512_roundscale_ps::<0>(a));
        let src_lanes = unpack__m512_to_f32_array(src);
        let expected: [f32; 16] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { src_lanes[i] });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_roundscale_ps::<0>(src, k, a) vs _mm512_roundscale_ps::<0>(a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_ps_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_ps_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_ps_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_ps::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0, 9.0, 0.0, 11.0, 0.0, 13.0, 0.0, 15.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_ps::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_ps::<0>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_ps_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_ps::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32,
                4.0f32, -5.0f32, 6.0f32, -7.0f32,
            ]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 2.0, 0.0, 4.0, 0.0, 6.0, 0.0, 0.0, 0.0, 2.0, 0.0, 4.0, 0.0, 6.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_ps::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_ps::<0>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_ps_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_ps::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32,
                1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32,
            ]),
        ));
        check_float_array_equality(&result, &[100.0, 0.0, 300.0, 0.0, 500.0, 0.0, 700.0, 0.0, 900.0, 0.0, 1100.0, 0.0, 1300.0, 0.0, 1500.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_ps::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_ps::<0>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_ps_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_ps::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
            ]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, 0.0, -3.4028235e38, 0.0, -3.4028235e38, 0.0, -3.4028235e38, 0.0, -3.4028235e38, 0.0, -3.4028235e38, 0.0, -3.4028235e38, 0.0, -3.4028235e38, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_ps::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_ps::<0>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_ps_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_ps::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
            ]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, 0.0, 3.4028235e38, 0.0, 3.4028235e38, 0.0, 3.4028235e38, 0.0, 3.4028235e38, 0.0, 3.4028235e38, 0.0, 3.4028235e38, 0.0, 3.4028235e38, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_ps::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_ps::<0>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_ps::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_ps::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_ps::<0>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_ps::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
            ]),
        ));
        check_float_array_equality(&result, &[f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_ps::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_ps::<0>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_ps::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
            ]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, 0.0, -0.0, 0.0, f32::INFINITY, 0.0, -0.0, 0.0, f32::INFINITY, 0.0, -0.0, 0.0, f32::INFINITY, 0.0, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_ps::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_ps::<0>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_ps_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_ps::<1>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0, 9.0, 0.0, 11.0, 0.0, 13.0, 0.0, 15.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_ps::<1>(create__mmask16_from(0b0101010101010101), create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_ps::<1>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_ps_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_ps_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_ps_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_ps::<255>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0, 9.0, 0.0, 11.0, 0.0, 13.0, 0.0, 15.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_ps::<255>(create__mmask16_from(0b0101010101010101), create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_ps::<255>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_ps_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_ps_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_ps_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_ps::<31>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0, 9.0, 0.0, 11.0, 0.0, 13.0, 0.0, 15.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_ps::<31>(create__mmask16_from(0b0101010101010101), create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_ps::<31>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_ps_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_ps_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_ps_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_ps::<32>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0, 9.0, 0.0, 11.0, 0.0, 13.0, 0.0, 15.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_ps::<32>(create__mmask16_from(0b0101010101010101), create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_ps::<32>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_ps_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_ps_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_ps_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ]);
        let k = create__mmask16_from(0b0101010101010101);
        let masked = unpack__m512_to_f32_array(_mm512_maskz_roundscale_ps::<0>(k, a));
        let plain = unpack__m512_to_f32_array(_mm512_roundscale_ps::<0>(a));
        let expected: [f32; 16] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { 0.0 });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_maskz_roundscale_ps::<0>(k, a) vs _mm512_roundscale_ps::<0>(a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_ps_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_ps_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_ps_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_roundscale_ps::<0>(create__m256_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_roundscale_ps::<0>(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_ps::<0>(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_ps_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_roundscale_ps::<0>(create__m256_from([
            0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32,
        ])));
        check_float_array_equality(&result, &[0.0, -1.0, 2.0, -3.0, 4.0, -5.0, 6.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_roundscale_ps::<0>(create__m256_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_ps::<0>(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_ps_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_roundscale_ps::<0>(create__m256_from([
            100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32,
        ])));
        check_float_array_equality(&result, &[100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0, 800.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_roundscale_ps::<0>(create__m256_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_ps::<0>(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_ps_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_roundscale_ps::<0>(create__m256_from([
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
        ])));
        check_float_array_equality(&result, &[-3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm256_roundscale_ps::<0>(create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_ps::<0>(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_ps_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_roundscale_ps::<0>(create__m256_from([
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
        ])));
        check_float_array_equality(&result, &[3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm256_roundscale_ps::<0>(create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_ps::<0>(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_roundscale_ps::<0>(create__m256_from([
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ])));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_roundscale_ps::<0>(create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_ps::<0>(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_roundscale_ps::<0>(create__m256_from([
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
        ])));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm256_roundscale_ps::<0>(create__m256_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_ps::<0>(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_roundscale_ps::<0>(create__m256_from([
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::MIN_POSITIVE / 2.0,
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::MIN_POSITIVE / 2.0,
        ])));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 0.0, f32::INFINITY, -f32::INFINITY, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_roundscale_ps::<0>(create__m256_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_ps::<0>(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_ps_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_roundscale_ps::<1>(create__m256_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_roundscale_ps::<1>(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_ps::<1>(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_ps_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_ps_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_ps_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_roundscale_ps::<255>(create__m256_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_roundscale_ps::<255>(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_ps::<255>(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_ps_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_ps_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_ps_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_roundscale_ps::<31>(create__m256_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_roundscale_ps::<31>(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_ps::<31>(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_ps_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_ps_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_ps_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_roundscale_ps::<32>(create__m256_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_roundscale_ps::<32>(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_ps::<32>(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_ps_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_ps_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_ps_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_roundscale_ps::<0>(
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        ));
        check_float_array_equality(&result, &[9.0, 2.0, 11.0, 4.0, 13.0, 6.0, 15.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_ps::<0>(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_ps::<0>(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_ps_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_roundscale_ps::<0>(
            create__m256_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]),
            create__mmask8_from(0b01010101),
            create__m256_from([10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0, 12.0, -3.0, 14.0, -5.0, 16.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_ps::<0>(create__m256_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]), create__mmask8_from(0b01010101), create__m256_from([10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_ps::<0>(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_ps_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_roundscale_ps::<0>(
            create__m256_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32,
            ]),
            create__mmask8_from(0b01010101),
            create__m256_from([
                110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32,
            ]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0, 310.0, 400.0, 510.0, 600.0, 710.0, 800.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_ps::<0>(create__m256_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32]), create__mmask8_from(0b01010101), create__m256_from([110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_ps::<0>(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_ps_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_roundscale_ps::<0>(
            create__m256_from([
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
            ]),
            create__mmask8_from(0b01010101),
            create__m256_from([
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
            ]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_ps::<0>(create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_ps::<0>(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_ps_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_roundscale_ps::<0>(
            create__m256_from([
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
            ]),
            create__mmask8_from(0b01010101),
            create__m256_from([
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
            ]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_ps::<0>(create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_ps::<0>(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_roundscale_ps::<0>(
            create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_ps::<0>(create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_ps::<0>(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_roundscale_ps::<0>(
            create__m256_from([
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
            ]),
            create__mmask8_from(0b01010101),
            create__m256_from([
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
            ]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_ps::<0>(create__m256_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__mmask8_from(0b01010101), create__m256_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_ps::<0>(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_roundscale_ps::<0>(
            create__m256_from([
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
            ]),
            create__mmask8_from(0b01010101),
            create__m256_from([
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
            ]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39, f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_ps::<0>(create__m256_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m256_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_ps::<0>(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_ps_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_roundscale_ps::<0>(
            create__m256_from([
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
            ]),
            create__mmask8_from(0b01010101),
            create__m256_from([
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
            ]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_ps::<0>(create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_ps::<0>(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_ps_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_ps_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_ps_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_roundscale_ps::<0>(
            create__m256_from([
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
            ]),
            create__mmask8_from(0b01010101),
            create__m256_from([
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
            ]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_ps::<0>(create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_ps::<0>(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_ps_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_ps_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_ps_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_roundscale_ps::<1>(
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        ));
        check_float_array_equality(&result, &[9.0, 2.0, 11.0, 4.0, 13.0, 6.0, 15.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_ps::<1>(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_ps::<1>(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_ps_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_ps_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_ps_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_roundscale_ps::<255>(
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        ));
        check_float_array_equality(&result, &[9.0, 2.0, 11.0, 4.0, 13.0, 6.0, 15.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_ps::<255>(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_ps::<255>(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_ps_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_ps_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_ps_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_roundscale_ps::<31>(
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        ));
        check_float_array_equality(&result, &[9.0, 2.0, 11.0, 4.0, 13.0, 6.0, 15.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_ps::<31>(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_ps::<31>(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_ps_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_ps_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_ps_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_roundscale_ps::<32>(
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        ));
        check_float_array_equality(&result, &[9.0, 2.0, 11.0, 4.0, 13.0, 6.0, 15.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_ps::<32>(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_ps::<32>(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_ps_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_ps_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_ps_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let src = create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m256_to_f32_array(_mm256_mask_roundscale_ps::<0>(src, k, a));
        let plain = unpack__m256_to_f32_array(_mm256_roundscale_ps::<0>(a));
        let src_lanes = unpack__m256_to_f32_array(src);
        let expected: [f32; 8] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { src_lanes[i] });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_mask_roundscale_ps::<0>(src, k, a) vs _mm256_roundscale_ps::<0>(a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_ps_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_ps_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_ps_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_roundscale_ps::<0>(
            create__mmask8_from(0b01010101),
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_ps::<0>(create__mmask8_from(0b01010101), create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_ps::<0>(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_ps_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_roundscale_ps::<0>(
            create__mmask8_from(0b01010101),
            create__m256_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 2.0, 0.0, 4.0, 0.0, 6.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_ps::<0>(create__mmask8_from(0b01010101), create__m256_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_ps::<0>(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_ps_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_roundscale_ps::<0>(
            create__mmask8_from(0b01010101),
            create__m256_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32,
            ]),
        ));
        check_float_array_equality(&result, &[100.0, 0.0, 300.0, 0.0, 500.0, 0.0, 700.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_ps::<0>(create__mmask8_from(0b01010101), create__m256_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_ps::<0>(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_ps_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_roundscale_ps::<0>(
            create__mmask8_from(0b01010101),
            create__m256_from([
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
            ]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, 0.0, -3.4028235e38, 0.0, -3.4028235e38, 0.0, -3.4028235e38, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_ps::<0>(create__mmask8_from(0b01010101), create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_ps::<0>(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_ps_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_roundscale_ps::<0>(
            create__mmask8_from(0b01010101),
            create__m256_from([
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
            ]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, 0.0, 3.4028235e38, 0.0, 3.4028235e38, 0.0, 3.4028235e38, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_ps::<0>(create__mmask8_from(0b01010101), create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_ps::<0>(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_roundscale_ps::<0>(
            create__mmask8_from(0b01010101),
            create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_ps::<0>(create__mmask8_from(0b01010101), create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_ps::<0>(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_roundscale_ps::<0>(
            create__mmask8_from(0b01010101),
            create__m256_from([
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
            ]),
        ));
        check_float_array_equality(&result, &[f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_ps::<0>(create__mmask8_from(0b01010101), create__m256_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_ps::<0>(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_roundscale_ps::<0>(
            create__mmask8_from(0b01010101),
            create__m256_from([
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
            ]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, 0.0, -0.0, 0.0, f32::INFINITY, 0.0, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_ps::<0>(create__mmask8_from(0b01010101), create__m256_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_ps::<0>(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_ps_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_roundscale_ps::<1>(
            create__mmask8_from(0b01010101),
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_ps::<1>(create__mmask8_from(0b01010101), create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_ps::<1>(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_ps_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_ps_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_ps_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_roundscale_ps::<255>(
            create__mmask8_from(0b01010101),
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_ps::<255>(create__mmask8_from(0b01010101), create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_ps::<255>(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_ps_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_ps_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_ps_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_roundscale_ps::<31>(
            create__mmask8_from(0b01010101),
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_ps::<31>(create__mmask8_from(0b01010101), create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_ps::<31>(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_ps_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_ps_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_ps_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_roundscale_ps::<32>(
            create__mmask8_from(0b01010101),
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_ps::<32>(create__mmask8_from(0b01010101), create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_ps::<32>(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_ps_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_ps_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_ps_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m256_to_f32_array(_mm256_maskz_roundscale_ps::<0>(k, a));
        let plain = unpack__m256_to_f32_array(_mm256_roundscale_ps::<0>(a));
        let expected: [f32; 8] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { 0.0 });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_maskz_roundscale_ps::<0>(k, a) vs _mm256_roundscale_ps::<0>(a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_ps_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_ps_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ps_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ps::<0>(create__m128_from([1.0, 2.0, 3.0, 4.0])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ps::<0>(create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ps::<0>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ps_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ps::<0>(create__m128_from([
            0.0f32, -1.0f32, 2.0f32, -3.0f32,
        ])));
        check_float_array_equality(&result, &[0.0, -1.0, 2.0, -3.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_roundscale_ps::<0>(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ps::<0>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ps_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ps::<0>(create__m128_from([
            100.0f32, 200.0f32, 300.0f32, 400.0f32,
        ])));
        check_float_array_equality(&result, &[100.0, 200.0, 300.0, 400.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_roundscale_ps::<0>(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ps::<0>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ps_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ps::<0>(create__m128_from([
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
        ])));
        check_float_array_equality(&result, &[-3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(
            |e| {
                crate::cpu::with_call(
                    e,
                    "_mm_roundscale_ps::<0>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))",
                )
            },
        )?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ps::<0>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ps_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ps::<0>(create__m128_from([
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
        ])));
        check_float_array_equality(&result, &[3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(
            |e| {
                crate::cpu::with_call(
                    e,
                    "_mm_roundscale_ps::<0>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))",
                )
            },
        )?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ps::<0>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ps::<0>(create__m128_from([0.0, 0.0, 0.0, 0.0])));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ps::<0>(create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ps::<0>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ps::<0>(create__m128_from([
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
        ])));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_roundscale_ps::<0>(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ps::<0>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ps::<0>(create__m128_from([
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::MIN_POSITIVE / 2.0,
        ])));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ps::<0>(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ps::<0>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ps_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ps::<1>(create__m128_from([1.0, 2.0, 3.0, 4.0])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ps::<1>(create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ps::<1>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ps_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ps_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ps_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ps::<255>(create__m128_from([1.0, 2.0, 3.0, 4.0])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0]).map_err(|e| {
            crate::cpu::with_call(e, "_mm_roundscale_ps::<255>(create__m128_from([1.0, 2.0, 3.0, 4.0]))")
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ps::<255>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ps_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ps_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ps_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ps::<31>(create__m128_from([1.0, 2.0, 3.0, 4.0])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0]).map_err(|e| {
            crate::cpu::with_call(e, "_mm_roundscale_ps::<31>(create__m128_from([1.0, 2.0, 3.0, 4.0]))")
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ps::<31>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ps_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ps_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ps_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ps::<32>(create__m128_from([1.0, 2.0, 3.0, 4.0])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0]).map_err(|e| {
            crate::cpu::with_call(e, "_mm_roundscale_ps::<32>(create__m128_from([1.0, 2.0, 3.0, 4.0]))")
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ps::<32>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ps_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ps_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ps_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ps::<0>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 7.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ps::<0>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ps::<0>(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ps_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ps::<0>(
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__mmask8_from(0b01010101),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0, 12.0, -3.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ps::<0>(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__mmask8_from(0b01010101), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ps::<0>(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ps_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ps::<0>(
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__mmask8_from(0b01010101),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0, 310.0, 400.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ps::<0>(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__mmask8_from(0b01010101), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ps::<0>(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ps_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ps::<0>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ps::<0>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ps::<0>(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ps_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ps::<0>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ps::<0>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ps::<0>(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ps::<0>(
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ps::<0>(create__m128_from([0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ps::<0>(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ps::<0>(
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ps::<0>(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__mmask8_from(0b01010101), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ps::<0>(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ps::<0>(
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ps::<0>(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ps::<0>(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ps_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ps::<0>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ps::<0>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ps::<0>(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ps_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ps_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ps_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ps::<0>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ps::<0>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ps::<0>(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ps_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ps_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ps_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ps::<1>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 7.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ps::<1>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ps::<1>(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ps_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ps_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ps_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ps::<255>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 7.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ps::<255>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_roundscale_ps::<255>(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ps_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ps_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ps_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ps::<31>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 7.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ps::<31>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ps::<31>(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ps_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ps_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ps_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ps::<32>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 7.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ps::<32>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ps::<32>(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ps_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ps_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ps_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m128_from([1.0, 2.0, 3.0, 4.0]);
        let src = create__m128_from([5.0, 6.0, 7.0, 8.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m128_to_f32_array(_mm_mask_roundscale_ps::<0>(src, k, a));
        let plain = unpack__m128_to_f32_array(_mm_roundscale_ps::<0>(a));
        let src_lanes = unpack__m128_to_f32_array(src);
        let expected: [f32; 4] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { src_lanes[i] });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(e, "_mm_mask_roundscale_ps::<0>(src, k, a) vs _mm_roundscale_ps::<0>(a)")
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ps_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ps_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ps_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ps::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ps::<0>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ps::<0>(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ps_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ps::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 2.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ps::<0>(create__mmask8_from(0b01010101), create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ps::<0>(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ps_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ps::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
        ));
        check_float_array_equality(&result, &[100.0, 0.0, 300.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ps::<0>(create__mmask8_from(0b01010101), create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ps::<0>(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ps_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ps::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, 0.0, -3.4028235e38, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ps::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ps::<0>(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ps_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ps::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, 0.0, 3.4028235e38, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ps::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ps::<0>(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ps::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ps::<0>(create__mmask8_from(0b01010101), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ps::<0>(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ps::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, 0.0, f32::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ps::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ps::<0>(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ps::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, 0.0, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ps::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ps::<0>(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ps_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ps::<1>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ps::<1>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ps::<1>(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ps_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ps_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ps_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ps::<255>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ps::<255>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ps::<255>(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ps_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ps_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ps_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ps::<31>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ps::<31>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ps::<31>(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ps_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ps_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ps_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ps::<32>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ps::<32>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ps::<32>(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ps_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ps_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ps_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m128_from([1.0, 2.0, 3.0, 4.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m128_to_f32_array(_mm_maskz_roundscale_ps::<0>(k, a));
        let plain = unpack__m128_to_f32_array(_mm_roundscale_ps::<0>(a));
        let expected: [f32; 4] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { 0.0 });
        check_float_array_equality(&masked, &expected)
            .map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ps::<0>(k, a) vs _mm_roundscale_ps::<0>(a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ps_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ps_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_pd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_pd::<0>(create__m512d_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_roundscale_pd::<0>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_pd::<0>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_pd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_pd::<0>(create__m512d_from([
            0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64,
        ])));
        check_float_array_equality(&result, &[0.0, -1.0, 2.0, -3.0, 4.0, -5.0, 6.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_pd::<0>(create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_pd::<0>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_pd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_pd::<0>(create__m512d_from([
            100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
        ])));
        check_float_array_equality(&result, &[100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0, 800.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_pd::<0>(create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_pd::<0>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_pd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_pd::<0>(create__m512d_from([
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
        ])));
        check_float_array_equality(&result, &[-1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_pd::<0>(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_pd::<0>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_pd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_pd::<0>(create__m512d_from([
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
        ])));
        check_float_array_equality(&result, &[1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_pd::<0>(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_pd::<0>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_pd::<0>(create__m512d_from([
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ])));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_roundscale_pd::<0>(create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_pd::<0>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_pd::<0>(create__m512d_from([
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
        ])));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_pd::<0>(create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_pd::<0>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_pd::<0>(create__m512d_from([
            f64::INFINITY,
            f64::NEG_INFINITY,
            -0.0,
            f64::MIN_POSITIVE / 2.0,
            f64::INFINITY,
            f64::NEG_INFINITY,
            -0.0,
            f64::MIN_POSITIVE / 2.0,
        ])));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY, -0.0, 0.0, f64::INFINITY, -f64::INFINITY, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_pd::<0>(create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_pd::<0>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_pd_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_pd::<1>(create__m512d_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_roundscale_pd::<1>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_pd::<1>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_pd_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_pd_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_pd_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_pd::<255>(create__m512d_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_roundscale_pd::<255>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_pd::<255>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_pd_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_pd_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_pd_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_pd::<31>(create__m512d_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_roundscale_pd::<31>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_pd::<31>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_pd_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_pd_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_pd_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_pd::<32>(create__m512d_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_roundscale_pd::<32>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_pd::<32>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_pd_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_pd_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_pd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_pd::<0>(
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        ));
        check_float_array_equality(&result, &[9.0, 2.0, 11.0, 4.0, 13.0, 6.0, 15.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_pd::<0>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_pd::<0>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_pd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_pd::<0>(
            create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]),
            create__mmask8_from(0b01010101),
            create__m512d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64, 14.0f64, 5.0f64, 16.0f64, 3.0f64]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0, 12.0, -3.0, 14.0, -5.0, 16.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_pd::<0>(create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]), create__mmask8_from(0b01010101), create__m512d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64, 14.0f64, 5.0f64, 16.0f64, 3.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_pd::<0>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_pd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_pd::<0>(
            create__m512d_from([
                100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
            ]),
            create__mmask8_from(0b01010101),
            create__m512d_from([
                110.0f64, 210.0f64, 310.0f64, 410.0f64, 510.0f64, 610.0f64, 710.0f64, 810.0f64,
            ]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0, 310.0, 400.0, 510.0, 600.0, 710.0, 800.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_pd::<0>(create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]), create__mmask8_from(0b01010101), create__m512d_from([110.0f64, 210.0f64, 310.0f64, 410.0f64, 510.0f64, 610.0f64, 710.0f64, 810.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_pd::<0>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_pd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_pd::<0>(
            create__m512d_from([
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
            ]),
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
            ]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_pd::<0>(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_pd::<0>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_pd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_pd::<0>(
            create__m512d_from([
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
            ]),
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
            ]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_pd::<0>(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_pd::<0>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_pd::<0>(
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_pd::<0>(create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_pd::<0>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_pd::<0>(
            create__m512d_from([
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
            ]),
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
            ]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_pd::<0>(create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]), create__mmask8_from(0b01010101), create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_pd::<0>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_pd::<0>(
            create__m512d_from([
                f64::INFINITY,
                f64::NEG_INFINITY,
                -0.0,
                f64::MIN_POSITIVE / 2.0,
                f64::INFINITY,
                f64::NEG_INFINITY,
                -0.0,
                f64::MIN_POSITIVE / 2.0,
            ]),
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::INFINITY,
                f64::NEG_INFINITY,
                -0.0,
                f64::MIN_POSITIVE / 2.0,
                f64::INFINITY,
                f64::NEG_INFINITY,
                -0.0,
                f64::MIN_POSITIVE / 2.0,
            ]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY, -0.0, 1.1125369292536007e-308, f64::INFINITY, -f64::INFINITY, -0.0, 1.1125369292536007e-308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_pd::<0>(create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_pd::<0>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_pd_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_pd::<0>(
            create__m512d_from([
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
            ]),
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
            ]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, -1.7976931348623157e308, 1.7976931348623157e308, -1.7976931348623157e308, 1.7976931348623157e308, -1.7976931348623157e308, 1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_pd::<0>(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_pd::<0>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_pd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_pd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_pd_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_pd::<0>(
            create__m512d_from([
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
            ]),
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
            ]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, 1.7976931348623157e308, -1.7976931348623157e308, 1.7976931348623157e308, -1.7976931348623157e308, 1.7976931348623157e308, -1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_pd::<0>(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_pd::<0>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_pd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_pd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_pd_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_pd::<1>(
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        ));
        check_float_array_equality(&result, &[9.0, 2.0, 11.0, 4.0, 13.0, 6.0, 15.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_pd::<1>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_roundscale_pd::<1>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_pd_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_pd_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_pd_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_pd::<255>(
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        ));
        check_float_array_equality(&result, &[9.0, 2.0, 11.0, 4.0, 13.0, 6.0, 15.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_pd::<255>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_pd::<255>(
                create_random__m512d(),
                create_random__mmask8(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_pd_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_pd_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_pd_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_pd::<31>(
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        ));
        check_float_array_equality(&result, &[9.0, 2.0, 11.0, 4.0, 13.0, 6.0, 15.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_pd::<31>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_pd::<31>(
                create_random__m512d(),
                create_random__mmask8(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_pd_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_pd_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_pd_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_pd::<32>(
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        ));
        check_float_array_equality(&result, &[9.0, 2.0, 11.0, 4.0, 13.0, 6.0, 15.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_pd::<32>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_pd::<32>(
                create_random__m512d(),
                create_random__mmask8(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_pd_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_pd_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_pd_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let src = create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m512d_to_f64_array(_mm512_mask_roundscale_pd::<0>(src, k, a));
        let plain = unpack__m512d_to_f64_array(_mm512_roundscale_pd::<0>(a));
        let src_lanes = unpack__m512d_to_f64_array(src);
        let expected: [f64; 8] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { src_lanes[i] });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_roundscale_pd::<0>(src, k, a) vs _mm512_roundscale_pd::<0>(a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_pd_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_pd_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_pd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_pd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 2.0, 0.0, 4.0, 0.0, 6.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_pd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m512d_from([
                100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
            ]),
        ));
        check_float_array_equality(&result, &[100.0, 0.0, 300.0, 0.0, 500.0, 0.0, 700.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_pd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
            ]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, 0.0, -1.7976931348623157e308, 0.0, -1.7976931348623157e308, 0.0, -1.7976931348623157e308, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_pd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
            ]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, 0.0, 1.7976931348623157e308, 0.0, 1.7976931348623157e308, 0.0, 1.7976931348623157e308, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
            ]),
        ));
        check_float_array_equality(&result, &[f64::NAN, 0.0, f64::NAN, 0.0, f64::NAN, 0.0, f64::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::INFINITY,
                f64::NEG_INFINITY,
                -0.0,
                f64::MIN_POSITIVE / 2.0,
                f64::INFINITY,
                f64::NEG_INFINITY,
                -0.0,
                f64::MIN_POSITIVE / 2.0,
            ]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, 0.0, -0.0, 0.0, f64::INFINITY, 0.0, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_pd_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_pd::<1>(
            create__mmask8_from(0b01010101),
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_pd::<1>(create__mmask8_from(0b01010101), create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_pd::<1>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_pd_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_pd_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_pd_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_pd::<255>(
            create__mmask8_from(0b01010101),
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_pd::<255>(create__mmask8_from(0b01010101), create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_pd::<255>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_pd_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_pd_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_pd_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_pd::<31>(
            create__mmask8_from(0b01010101),
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_pd::<31>(create__mmask8_from(0b01010101), create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_pd::<31>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_pd_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_pd_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_pd_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_pd::<32>(
            create__mmask8_from(0b01010101),
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_pd::<32>(create__mmask8_from(0b01010101), create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_pd::<32>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_pd_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_pd_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_pd_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_pd::<0>(k, a));
        let plain = unpack__m512d_to_f64_array(_mm512_roundscale_pd::<0>(a));
        let expected: [f64; 8] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { 0.0 });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_maskz_roundscale_pd::<0>(k, a) vs _mm512_roundscale_pd::<0>(a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_pd_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_pd_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_pd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_roundscale_pd::<0>(create__m256d_from([1.0, 2.0, 3.0, 4.0])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0]).map_err(|e| {
            crate::cpu::with_call(e, "_mm256_roundscale_pd::<0>(create__m256d_from([1.0, 2.0, 3.0, 4.0]))")
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_pd::<0>(create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_pd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_roundscale_pd::<0>(create__m256d_from([
            0.0f64, -1.0f64, 2.0f64, -3.0f64,
        ])));
        check_float_array_equality(&result, &[0.0, -1.0, 2.0, -3.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_roundscale_pd::<0>(create__m256d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_pd::<0>(create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_pd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_roundscale_pd::<0>(create__m256d_from([
            100.0f64, 200.0f64, 300.0f64, 400.0f64,
        ])));
        check_float_array_equality(&result, &[100.0, 200.0, 300.0, 400.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_roundscale_pd::<0>(create__m256d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_pd::<0>(create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_pd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_roundscale_pd::<0>(create__m256d_from([
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
        ])));
        check_float_array_equality(
            &result,
            &[
                -1.7976931348623157e308,
                -1.7976931348623157e308,
                -1.7976931348623157e308,
                -1.7976931348623157e308,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_roundscale_pd::<0>(create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_pd::<0>(create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_pd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_roundscale_pd::<0>(create__m256d_from([
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
        ])));
        check_float_array_equality(
            &result,
            &[
                1.7976931348623157e308,
                1.7976931348623157e308,
                1.7976931348623157e308,
                1.7976931348623157e308,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_roundscale_pd::<0>(create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_pd::<0>(create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_roundscale_pd::<0>(create__m256d_from([0.0, 0.0, 0.0, 0.0])));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(e, "_mm256_roundscale_pd::<0>(create__m256d_from([0.0, 0.0, 0.0, 0.0]))")
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_pd::<0>(create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_roundscale_pd::<0>(create__m256d_from([
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
        ])));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN, f64::NAN, f64::NAN]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_roundscale_pd::<0>(create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_pd::<0>(create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_roundscale_pd::<0>(create__m256d_from([
            f64::INFINITY,
            f64::NEG_INFINITY,
            -0.0,
            f64::MIN_POSITIVE / 2.0,
        ])));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_roundscale_pd::<0>(create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_pd::<0>(create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_pd_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_roundscale_pd::<1>(create__m256d_from([1.0, 2.0, 3.0, 4.0])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0]).map_err(|e| {
            crate::cpu::with_call(e, "_mm256_roundscale_pd::<1>(create__m256d_from([1.0, 2.0, 3.0, 4.0]))")
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_pd::<1>(create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_pd_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_pd_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_pd_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_roundscale_pd::<255>(create__m256d_from([1.0, 2.0, 3.0, 4.0])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_roundscale_pd::<255>(create__m256d_from([1.0, 2.0, 3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_pd::<255>(create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_pd_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_pd_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_pd_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_roundscale_pd::<31>(create__m256d_from([1.0, 2.0, 3.0, 4.0])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_roundscale_pd::<31>(create__m256d_from([1.0, 2.0, 3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_pd::<31>(create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_pd_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_pd_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_roundscale_pd_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_roundscale_pd::<32>(create__m256d_from([1.0, 2.0, 3.0, 4.0])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_roundscale_pd::<32>(create__m256d_from([1.0, 2.0, 3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_roundscale_pd::<32>(create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_roundscale_pd_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_roundscale_pd_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_pd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_roundscale_pd::<0>(
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m256d_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 7.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_pd::<0>(create__m256d_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m256d_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_pd::<0>(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_pd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_roundscale_pd::<0>(
            create__m256d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64]),
            create__mmask8_from(0b01010101),
            create__m256d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0, 12.0, -3.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_pd::<0>(create__m256d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64]), create__mmask8_from(0b01010101), create__m256d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_pd::<0>(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_pd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_roundscale_pd::<0>(
            create__m256d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64]),
            create__mmask8_from(0b01010101),
            create__m256d_from([110.0f64, 210.0f64, 310.0f64, 410.0f64]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0, 310.0, 400.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_pd::<0>(create__m256d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64]), create__mmask8_from(0b01010101), create__m256d_from([110.0f64, 210.0f64, 310.0f64, 410.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_pd::<0>(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_pd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_roundscale_pd::<0>(
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_pd::<0>(create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_pd::<0>(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_pd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_roundscale_pd::<0>(
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_pd::<0>(create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_pd::<0>(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_roundscale_pd::<0>(
            create__m256d_from([0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m256d_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_pd::<0>(create__m256d_from([0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m256d_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_pd::<0>(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_roundscale_pd::<0>(
            create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]),
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN, f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_pd::<0>(create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]), create__mmask8_from(0b01010101), create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_pd::<0>(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_roundscale_pd::<0>(
            create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]),
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY, -0.0, 1.1125369292536007e-308]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_pd::<0>(create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_pd::<0>(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_pd_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_roundscale_pd::<0>(
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, -1.7976931348623157e308, 1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_pd::<0>(create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_pd::<0>(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_pd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_pd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_pd_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_roundscale_pd::<0>(
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, 1.7976931348623157e308, -1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_pd::<0>(create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_pd::<0>(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_pd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_pd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_pd_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_roundscale_pd::<1>(
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m256d_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 7.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_pd::<1>(create__m256d_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m256d_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_roundscale_pd::<1>(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_pd_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_pd_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_pd_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_roundscale_pd::<255>(
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m256d_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 7.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_pd::<255>(create__m256d_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m256d_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_roundscale_pd::<255>(
                create_random__m256d(),
                create_random__mmask8(),
                create_random__m256d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_pd_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_pd_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_pd_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_roundscale_pd::<31>(
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m256d_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 7.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_pd::<31>(create__m256d_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m256d_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_roundscale_pd::<31>(
                create_random__m256d(),
                create_random__mmask8(),
                create_random__m256d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_pd_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_pd_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_pd_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_roundscale_pd::<32>(
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m256d_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 7.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_roundscale_pd::<32>(create__m256d_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m256d_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_roundscale_pd::<32>(
                create_random__m256d(),
                create_random__mmask8(),
                create_random__m256d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_pd_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_pd_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_roundscale_pd_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m256d_from([1.0, 2.0, 3.0, 4.0]);
        let src = create__m256d_from([5.0, 6.0, 7.0, 8.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m256d_to_f64_array(_mm256_mask_roundscale_pd::<0>(src, k, a));
        let plain = unpack__m256d_to_f64_array(_mm256_roundscale_pd::<0>(a));
        let src_lanes = unpack__m256d_to_f64_array(src);
        let expected: [f64; 4] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { src_lanes[i] });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_mask_roundscale_pd::<0>(src, k, a) vs _mm256_roundscale_pd::<0>(a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_roundscale_pd_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_roundscale_pd_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_pd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m256d_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_pd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 2.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m256d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_pd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64]),
        ));
        check_float_array_equality(&result, &[100.0, 0.0, 300.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m256d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_pd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, 0.0, -1.7976931348623157e308, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_pd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, 0.0, 1.7976931348623157e308, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m256d_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, 0.0, f64::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, 0.0, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_pd_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_roundscale_pd::<1>(
            create__mmask8_from(0b01010101),
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_pd::<1>(create__mmask8_from(0b01010101), create__m256d_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_pd::<1>(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_pd_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_pd_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_pd_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_roundscale_pd::<255>(
            create__mmask8_from(0b01010101),
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_pd::<255>(create__mmask8_from(0b01010101), create__m256d_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_pd::<255>(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_pd_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_pd_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_pd_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_roundscale_pd::<31>(
            create__mmask8_from(0b01010101),
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_pd::<31>(create__mmask8_from(0b01010101), create__m256d_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_pd::<31>(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_pd_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_pd_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_pd_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_roundscale_pd::<32>(
            create__mmask8_from(0b01010101),
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_roundscale_pd::<32>(create__mmask8_from(0b01010101), create__m256d_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_roundscale_pd::<32>(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_pd_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_pd_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_roundscale_pd_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m256d_from([1.0, 2.0, 3.0, 4.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m256d_to_f64_array(_mm256_maskz_roundscale_pd::<0>(k, a));
        let plain = unpack__m256d_to_f64_array(_mm256_roundscale_pd::<0>(a));
        let expected: [f64; 4] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { 0.0 });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_maskz_roundscale_pd::<0>(k, a) vs _mm256_roundscale_pd::<0>(a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_roundscale_pd_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_roundscale_pd_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_pd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_pd::<0>(create__m128d_from([1.0, 2.0])));
        check_float_array_equality(&result, &[1.0, 2.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_pd::<0>(create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_pd::<0>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_pd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_pd::<0>(create__m128d_from([0.0f64, -1.0f64])));
        check_float_array_equality(&result, &[0.0, -1.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_pd::<0>(create__m128d_from([0.0f64, -1.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_pd::<0>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_pd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_pd::<0>(create__m128d_from([100.0f64, 200.0f64])));
        check_float_array_equality(&result, &[100.0, 200.0]).map_err(|e| {
            crate::cpu::with_call(e, "_mm_roundscale_pd::<0>(create__m128d_from([100.0f64, 200.0f64]))")
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_pd::<0>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_pd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_pd::<0>(create__m128d_from([f64::MIN, f64::MIN])));
        check_float_array_equality(&result, &[-1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| {
            crate::cpu::with_call(e, "_mm_roundscale_pd::<0>(create__m128d_from([f64::MIN, f64::MIN]))")
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_pd::<0>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_pd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_pd::<0>(create__m128d_from([f64::MAX, f64::MAX])));
        check_float_array_equality(&result, &[1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| {
            crate::cpu::with_call(e, "_mm_roundscale_pd::<0>(create__m128d_from([f64::MAX, f64::MAX]))")
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_pd::<0>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_pd::<0>(create__m128d_from([0.0, 0.0])));
        check_float_array_equality(&result, &[0.0, 0.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_pd::<0>(create__m128d_from([0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_pd::<0>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_pd::<0>(create__m128d_from([f64::NAN, f64::NAN])));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN]).map_err(|e| {
            crate::cpu::with_call(e, "_mm_roundscale_pd::<0>(create__m128d_from([f64::NAN, f64::NAN]))")
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_pd::<0>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_pd::<0>(create__m128d_from([
            f64::INFINITY,
            f64::NEG_INFINITY,
        ])));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_roundscale_pd::<0>(create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_pd::<0>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_pd_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_pd::<1>(create__m128d_from([1.0, 2.0])));
        check_float_array_equality(&result, &[1.0, 2.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_pd::<1>(create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_pd::<1>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_pd_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_pd_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_pd_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_pd::<255>(create__m128d_from([1.0, 2.0])));
        check_float_array_equality(&result, &[1.0, 2.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_pd::<255>(create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_pd::<255>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_pd_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_pd_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_pd_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_pd::<31>(create__m128d_from([1.0, 2.0])));
        check_float_array_equality(&result, &[1.0, 2.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_pd::<31>(create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_pd::<31>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_pd_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_pd_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_pd_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_pd::<32>(create__m128d_from([1.0, 2.0])));
        check_float_array_equality(&result, &[1.0, 2.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_pd::<32>(create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_pd::<32>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_pd_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_pd_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_pd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_pd::<0>(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_pd::<0>(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_roundscale_pd::<0>(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_pd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_pd::<0>(
            create__m128d_from([0.0f64, -1.0f64]),
            create__mmask8_from(0b01010101),
            create__m128d_from([10.0f64, 9.0f64]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_pd::<0>(create__m128d_from([0.0f64, -1.0f64]), create__mmask8_from(0b01010101), create__m128d_from([10.0f64, 9.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_roundscale_pd::<0>(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_pd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_pd::<0>(
            create__m128d_from([100.0f64, 200.0f64]),
            create__mmask8_from(0b01010101),
            create__m128d_from([110.0f64, 210.0f64]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_pd::<0>(create__m128d_from([100.0f64, 200.0f64]), create__mmask8_from(0b01010101), create__m128d_from([110.0f64, 210.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_roundscale_pd::<0>(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_pd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_pd::<0>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_pd::<0>(create__m128d_from([f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_roundscale_pd::<0>(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_pd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_pd::<0>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_pd::<0>(create__m128d_from([f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_roundscale_pd::<0>(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_pd::<0>(
            create__m128d_from([0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_pd::<0>(create__m128d_from([0.0, 0.0]), create__mmask8_from(0b01010101), create__m128d_from([0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_roundscale_pd::<0>(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_pd::<0>(
            create__m128d_from([f64::NAN, f64::NAN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_pd::<0>(create__m128d_from([f64::NAN, f64::NAN]), create__mmask8_from(0b01010101), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_roundscale_pd::<0>(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_pd::<0>(
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_pd::<0>(create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__mmask8_from(0b01010101), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_roundscale_pd::<0>(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_pd_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_pd::<0>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_pd::<0>(create__m128d_from([f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_roundscale_pd::<0>(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_pd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_pd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_pd_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_pd::<0>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_pd::<0>(create__m128d_from([f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_roundscale_pd::<0>(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_pd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_pd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_pd_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_pd::<1>(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_pd::<1>(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_roundscale_pd::<1>(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_pd_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_pd_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_pd_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_pd::<255>(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_pd::<255>(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_roundscale_pd::<255>(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_pd_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_pd_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_pd_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_pd::<31>(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_pd::<31>(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_roundscale_pd::<31>(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_pd_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_pd_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_pd_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_pd::<32>(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_pd::<32>(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_roundscale_pd::<32>(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_pd_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_pd_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_pd_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m128d_from([1.0, 2.0]);
        let src = create__m128d_from([3.0, 4.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m128d_to_f64_array(_mm_mask_roundscale_pd::<0>(src, k, a));
        let plain = unpack__m128d_to_f64_array(_mm_roundscale_pd::<0>(a));
        let src_lanes = unpack__m128d_to_f64_array(src);
        let expected: [f64; 2] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { src_lanes[i] });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(e, "_mm_mask_roundscale_pd::<0>(src, k, a) vs _mm_roundscale_pd::<0>(a)")
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_pd_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_pd_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_pd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_pd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0f64, -1.0f64]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m128d_from([0.0f64, -1.0f64]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_pd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([100.0f64, 200.0f64]),
        ));
        check_float_array_equality(&result, &[100.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m128d_from([100.0f64, 200.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_pd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_pd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m128d_from([0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_pd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_pd::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_pd::<0>(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_pd_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_pd::<1>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_roundscale_pd::<1>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_pd::<1>(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_pd_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_pd_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_pd_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_pd::<255>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_roundscale_pd::<255>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_pd::<255>(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_pd_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_pd_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_pd_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_pd::<31>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_roundscale_pd::<31>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_pd::<31>(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_pd_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_pd_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_pd_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_pd::<32>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_roundscale_pd::<32>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_pd::<32>(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_pd_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_pd_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_pd_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m128d_from([1.0, 2.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m128d_to_f64_array(_mm_maskz_roundscale_pd::<0>(k, a));
        let plain = unpack__m128d_to_f64_array(_mm_roundscale_pd::<0>(a));
        let expected: [f64; 2] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { 0.0 });
        check_float_array_equality(&masked, &expected)
            .map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_pd::<0>(k, a) vs _mm_roundscale_pd::<0>(a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_pd_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_pd_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_round_ps_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_round_ps::<0, 8>(create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_round_ps::<0, 8>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_round_ps::<0, 8>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_round_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_round_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_round_ps_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_round_ps::<0, 8>(create__m512_from([
            0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32,
            4.0f32, -5.0f32, 6.0f32, -7.0f32,
        ])));
        check_float_array_equality(&result, &[0.0, -1.0, 2.0, -3.0, 4.0, -5.0, 6.0, -7.0, 0.0, -1.0, 2.0, -3.0, 4.0, -5.0, 6.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_round_ps::<0, 8>(create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_round_ps::<0, 8>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_round_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_round_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_round_ps_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_round_ps::<0, 8>(create__m512_from([
            100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32,
            1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32,
        ])));
        check_float_array_equality(&result, &[100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0, 800.0, 900.0, 1000.0, 1100.0, 1200.0, 1300.0, 1400.0, 1500.0, 1600.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_round_ps::<0, 8>(create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_round_ps::<0, 8>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_round_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_round_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_round_ps_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_round_ps::<0, 8>(create__m512_from([
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
        ])));
        check_float_array_equality(&result, &[-3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_round_ps::<0, 8>(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_round_ps::<0, 8>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_round_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_round_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_round_ps_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_round_ps::<0, 8>(create__m512_from([
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
        ])));
        check_float_array_equality(&result, &[3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_round_ps::<0, 8>(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_round_ps::<0, 8>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_round_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_round_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_round_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_round_ps::<0, 8>(create__m512_from([
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ])));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_round_ps::<0, 8>(create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_round_ps::<0, 8>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_round_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_round_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_round_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_round_ps::<0, 8>(create__m512_from([
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
        ])));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_round_ps::<0, 8>(create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_round_ps::<0, 8>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_round_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_round_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_round_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_roundscale_round_ps::<0, 8>(create__m512_from([
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::MIN_POSITIVE / 2.0,
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::MIN_POSITIVE / 2.0,
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::MIN_POSITIVE / 2.0,
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::MIN_POSITIVE / 2.0,
        ])));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 0.0, f32::INFINITY, -f32::INFINITY, -0.0, 0.0, f32::INFINITY, -f32::INFINITY, -0.0, 0.0, f32::INFINITY, -f32::INFINITY, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_round_ps::<0, 8>(create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_round_ps::<0, 8>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_round_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_round_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_ps_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_round_ps::<0, 8>(
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        ));
        check_float_array_equality(&result, &[17.0, 2.0, 19.0, 4.0, 21.0, 6.0, 23.0, 8.0, 25.0, 10.0, 27.0, 12.0, 29.0, 14.0, 31.0, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_ps::<0, 8>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__mmask16_from(0b0101010101010101), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_ps::<0, 8>(
                create_random__m512(),
                create_random__mmask16(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_ps_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_round_ps::<0, 8>(
            create__m512_from([
                0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32,
                4.0f32, -5.0f32, 6.0f32, -7.0f32,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32, 10.0f32, 9.0f32, 12.0f32, 7.0f32,
                14.0f32, 5.0f32, 16.0f32, 3.0f32,
            ]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0, 12.0, -3.0, 14.0, -5.0, 16.0, -7.0, 10.0, -1.0, 12.0, -3.0, 14.0, -5.0, 16.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_ps::<0, 8>(create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]), create__mmask16_from(0b0101010101010101), create__m512_from([10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32, 10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_ps::<0, 8>(
                create_random__m512(),
                create_random__mmask16(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_ps_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_round_ps::<0, 8>(
            create__m512_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32,
                1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32, 910.0f32, 1010.0f32,
                1110.0f32, 1210.0f32, 1310.0f32, 1410.0f32, 1510.0f32, 1610.0f32,
            ]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0, 310.0, 400.0, 510.0, 600.0, 710.0, 800.0, 910.0, 1000.0, 1110.0, 1200.0, 1310.0, 1400.0, 1510.0, 1600.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_ps::<0, 8>(create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]), create__mmask16_from(0b0101010101010101), create__m512_from([110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32, 910.0f32, 1010.0f32, 1110.0f32, 1210.0f32, 1310.0f32, 1410.0f32, 1510.0f32, 1610.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_ps::<0, 8>(
                create_random__m512(),
                create_random__mmask16(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_ps_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_round_ps::<0, 8>(
            create__m512_from([
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
            ]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_ps::<0, 8>(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_ps::<0, 8>(
                create_random__m512(),
                create_random__mmask16(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_ps_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_round_ps::<0, 8>(
            create__m512_from([
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
            ]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_ps::<0, 8>(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_ps::<0, 8>(
                create_random__m512(),
                create_random__mmask16(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_round_ps::<0, 8>(
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_ps::<0, 8>(create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__mmask16_from(0b0101010101010101), create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_ps::<0, 8>(
                create_random__m512(),
                create_random__mmask16(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_round_ps::<0, 8>(
            create__m512_from([
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
            ]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_ps::<0, 8>(create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_ps::<0, 8>(
                create_random__m512(),
                create_random__mmask16(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_round_ps::<0, 8>(
            create__m512_from([
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
            ]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39, f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39, f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39, f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_ps::<0, 8>(create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_ps::<0, 8>(
                create_random__m512(),
                create_random__mmask16(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_ps_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_round_ps::<0, 8>(
            create__m512_from([
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
            ]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_ps::<0, 8>(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_ps::<0, 8>(
                create_random__m512(),
                create_random__mmask16(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_ps_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_ps_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_ps_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_roundscale_round_ps::<0, 8>(
            create__m512_from([
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
            ]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38, -3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_ps::<0, 8>(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_ps::<0, 8>(
                create_random__m512(),
                create_random__mmask16(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_ps_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_ps_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_ps_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ]);
        let src = create__m512_from([
            17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
        ]);
        let k = create__mmask16_from(0b0101010101010101);
        let masked = unpack__m512_to_f32_array(_mm512_mask_roundscale_round_ps::<0, 8>(src, k, a));
        let plain = unpack__m512_to_f32_array(_mm512_roundscale_round_ps::<0, 8>(a));
        let src_lanes = unpack__m512_to_f32_array(src);
        let expected: [f32; 16] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { src_lanes[i] });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_roundscale_round_ps::<0, 8>(src, k, a) vs _mm512_roundscale_round_ps::<0, 8>(a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_ps_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_ps_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_round_ps::<0, 8>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0, 9.0, 0.0, 11.0, 0.0, 13.0, 0.0, 15.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_round_ps::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_round_ps::<0, 8>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_round_ps::<0, 8>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32,
                4.0f32, -5.0f32, 6.0f32, -7.0f32,
            ]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 2.0, 0.0, 4.0, 0.0, 6.0, 0.0, 0.0, 0.0, 2.0, 0.0, 4.0, 0.0, 6.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_round_ps::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_round_ps::<0, 8>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_round_ps::<0, 8>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32,
                1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32,
            ]),
        ));
        check_float_array_equality(&result, &[100.0, 0.0, 300.0, 0.0, 500.0, 0.0, 700.0, 0.0, 900.0, 0.0, 1100.0, 0.0, 1300.0, 0.0, 1500.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_round_ps::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_round_ps::<0, 8>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_round_ps::<0, 8>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
                f32::MIN,
            ]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, 0.0, -3.4028235e38, 0.0, -3.4028235e38, 0.0, -3.4028235e38, 0.0, -3.4028235e38, 0.0, -3.4028235e38, 0.0, -3.4028235e38, 0.0, -3.4028235e38, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_round_ps::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_round_ps::<0, 8>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_round_ps::<0, 8>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
                f32::MAX,
            ]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, 0.0, 3.4028235e38, 0.0, 3.4028235e38, 0.0, 3.4028235e38, 0.0, 3.4028235e38, 0.0, 3.4028235e38, 0.0, 3.4028235e38, 0.0, 3.4028235e38, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_round_ps::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_round_ps::<0, 8>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_round_ps::<0, 8>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_round_ps::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_round_ps::<0, 8>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_round_ps::<0, 8>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
                f32::NAN,
            ]),
        ));
        check_float_array_equality(&result, &[f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_round_ps::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_round_ps::<0, 8>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_roundscale_round_ps::<0, 8>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
                f32::INFINITY,
                f32::NEG_INFINITY,
                -0.0,
                f32::MIN_POSITIVE / 2.0,
            ]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, 0.0, -0.0, 0.0, f32::INFINITY, 0.0, -0.0, 0.0, f32::INFINITY, 0.0, -0.0, 0.0, f32::INFINITY, 0.0, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_round_ps::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_round_ps::<0, 8>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ]);
        let k = create__mmask16_from(0b0101010101010101);
        let masked = unpack__m512_to_f32_array(_mm512_maskz_roundscale_round_ps::<0, 8>(k, a));
        let plain = unpack__m512_to_f32_array(_mm512_roundscale_round_ps::<0, 8>(a));
        let expected: [f32; 16] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { 0.0 });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_maskz_roundscale_round_ps::<0, 8>(k, a) vs _mm512_roundscale_round_ps::<0, 8>(a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_ps_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_ps_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_round_pd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_round_pd::<0, 8>(create__m512d_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_roundscale_round_pd::<0, 8>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_round_pd::<0, 8>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_round_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_round_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_round_pd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_round_pd::<0, 8>(create__m512d_from([
            0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64,
        ])));
        check_float_array_equality(&result, &[0.0, -1.0, 2.0, -3.0, 4.0, -5.0, 6.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_round_pd::<0, 8>(create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_round_pd::<0, 8>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_round_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_round_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_round_pd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_round_pd::<0, 8>(create__m512d_from([
            100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
        ])));
        check_float_array_equality(&result, &[100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0, 800.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_round_pd::<0, 8>(create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_round_pd::<0, 8>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_round_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_round_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_round_pd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_round_pd::<0, 8>(create__m512d_from([
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
        ])));
        check_float_array_equality(&result, &[-1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_round_pd::<0, 8>(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_round_pd::<0, 8>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_round_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_round_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_round_pd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_round_pd::<0, 8>(create__m512d_from([
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
        ])));
        check_float_array_equality(&result, &[1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_round_pd::<0, 8>(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_round_pd::<0, 8>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_round_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_round_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_round_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_round_pd::<0, 8>(create__m512d_from([
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ])));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_roundscale_round_pd::<0, 8>(create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_round_pd::<0, 8>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_round_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_round_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_round_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_round_pd::<0, 8>(create__m512d_from([
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
        ])));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_round_pd::<0, 8>(create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_round_pd::<0, 8>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_round_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_round_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_roundscale_round_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_roundscale_round_pd::<0, 8>(create__m512d_from([
            f64::INFINITY,
            f64::NEG_INFINITY,
            -0.0,
            f64::MIN_POSITIVE / 2.0,
            f64::INFINITY,
            f64::NEG_INFINITY,
            -0.0,
            f64::MIN_POSITIVE / 2.0,
        ])));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY, -0.0, 0.0, f64::INFINITY, -f64::INFINITY, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_roundscale_round_pd::<0, 8>(create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_roundscale_round_pd::<0, 8>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_roundscale_round_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_roundscale_round_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_pd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_round_pd::<0, 8>(
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        ));
        check_float_array_equality(&result, &[9.0, 2.0, 11.0, 4.0, 13.0, 6.0, 15.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_pd::<0, 8>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_pd::<0, 8>(
                create_random__m512d(),
                create_random__mmask8(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_pd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_round_pd::<0, 8>(
            create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]),
            create__mmask8_from(0b01010101),
            create__m512d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64, 14.0f64, 5.0f64, 16.0f64, 3.0f64]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0, 12.0, -3.0, 14.0, -5.0, 16.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_pd::<0, 8>(create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]), create__mmask8_from(0b01010101), create__m512d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64, 14.0f64, 5.0f64, 16.0f64, 3.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_pd::<0, 8>(
                create_random__m512d(),
                create_random__mmask8(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_pd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_round_pd::<0, 8>(
            create__m512d_from([
                100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
            ]),
            create__mmask8_from(0b01010101),
            create__m512d_from([
                110.0f64, 210.0f64, 310.0f64, 410.0f64, 510.0f64, 610.0f64, 710.0f64, 810.0f64,
            ]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0, 310.0, 400.0, 510.0, 600.0, 710.0, 800.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_pd::<0, 8>(create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]), create__mmask8_from(0b01010101), create__m512d_from([110.0f64, 210.0f64, 310.0f64, 410.0f64, 510.0f64, 610.0f64, 710.0f64, 810.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_pd::<0, 8>(
                create_random__m512d(),
                create_random__mmask8(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_pd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_round_pd::<0, 8>(
            create__m512d_from([
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
            ]),
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
            ]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_pd::<0, 8>(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_pd::<0, 8>(
                create_random__m512d(),
                create_random__mmask8(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_pd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_round_pd::<0, 8>(
            create__m512d_from([
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
            ]),
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
            ]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_pd::<0, 8>(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_pd::<0, 8>(
                create_random__m512d(),
                create_random__mmask8(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_round_pd::<0, 8>(
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_pd::<0, 8>(create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_pd::<0, 8>(
                create_random__m512d(),
                create_random__mmask8(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_round_pd::<0, 8>(
            create__m512d_from([
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
            ]),
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
            ]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_pd::<0, 8>(create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]), create__mmask8_from(0b01010101), create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_pd::<0, 8>(
                create_random__m512d(),
                create_random__mmask8(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_round_pd::<0, 8>(
            create__m512d_from([
                f64::INFINITY,
                f64::NEG_INFINITY,
                -0.0,
                f64::MIN_POSITIVE / 2.0,
                f64::INFINITY,
                f64::NEG_INFINITY,
                -0.0,
                f64::MIN_POSITIVE / 2.0,
            ]),
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::INFINITY,
                f64::NEG_INFINITY,
                -0.0,
                f64::MIN_POSITIVE / 2.0,
                f64::INFINITY,
                f64::NEG_INFINITY,
                -0.0,
                f64::MIN_POSITIVE / 2.0,
            ]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY, -0.0, 1.1125369292536007e-308, f64::INFINITY, -f64::INFINITY, -0.0, 1.1125369292536007e-308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_pd::<0, 8>(create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_pd::<0, 8>(
                create_random__m512d(),
                create_random__mmask8(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_pd_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_round_pd::<0, 8>(
            create__m512d_from([
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
            ]),
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
            ]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, -1.7976931348623157e308, 1.7976931348623157e308, -1.7976931348623157e308, 1.7976931348623157e308, -1.7976931348623157e308, 1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_pd::<0, 8>(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_pd::<0, 8>(
                create_random__m512d(),
                create_random__mmask8(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_pd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_pd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_pd_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_roundscale_round_pd::<0, 8>(
            create__m512d_from([
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
            ]),
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
            ]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, 1.7976931348623157e308, -1.7976931348623157e308, 1.7976931348623157e308, -1.7976931348623157e308, 1.7976931348623157e308, -1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_roundscale_round_pd::<0, 8>(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_roundscale_round_pd::<0, 8>(
                create_random__m512d(),
                create_random__mmask8(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_pd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_pd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_roundscale_round_pd_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let src = create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m512d_to_f64_array(_mm512_mask_roundscale_round_pd::<0, 8>(src, k, a));
        let plain = unpack__m512d_to_f64_array(_mm512_roundscale_round_pd::<0, 8>(a));
        let src_lanes = unpack__m512d_to_f64_array(src);
        let expected: [f64; 8] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { src_lanes[i] });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_roundscale_round_pd::<0, 8>(src, k, a) vs _mm512_roundscale_round_pd::<0, 8>(a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_roundscale_round_pd_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_roundscale_round_pd_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_round_pd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_round_pd::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_round_pd::<0, 8>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_round_pd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 2.0, 0.0, 4.0, 0.0, 6.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_round_pd::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_round_pd::<0, 8>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_round_pd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m512d_from([
                100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
            ]),
        ));
        check_float_array_equality(&result, &[100.0, 0.0, 300.0, 0.0, 500.0, 0.0, 700.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_round_pd::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_round_pd::<0, 8>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_round_pd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
                f64::MIN,
            ]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, 0.0, -1.7976931348623157e308, 0.0, -1.7976931348623157e308, 0.0, -1.7976931348623157e308, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_round_pd::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_round_pd::<0, 8>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_round_pd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
                f64::MAX,
            ]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, 0.0, 1.7976931348623157e308, 0.0, 1.7976931348623157e308, 0.0, 1.7976931348623157e308, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_round_pd::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_round_pd::<0, 8>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_round_pd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_round_pd::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_round_pd::<0, 8>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_round_pd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
                f64::NAN,
            ]),
        ));
        check_float_array_equality(&result, &[f64::NAN, 0.0, f64::NAN, 0.0, f64::NAN, 0.0, f64::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_round_pd::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_round_pd::<0, 8>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_round_pd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m512d_from([
                f64::INFINITY,
                f64::NEG_INFINITY,
                -0.0,
                f64::MIN_POSITIVE / 2.0,
                f64::INFINITY,
                f64::NEG_INFINITY,
                -0.0,
                f64::MIN_POSITIVE / 2.0,
            ]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, 0.0, -0.0, 0.0, f64::INFINITY, 0.0, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_roundscale_round_pd::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_roundscale_round_pd::<0, 8>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m512d_to_f64_array(_mm512_maskz_roundscale_round_pd::<0, 8>(k, a));
        let plain = unpack__m512d_to_f64_array(_mm512_roundscale_round_pd::<0, 8>(a));
        let expected: [f64; 8] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { 0.0 });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_maskz_roundscale_round_pd::<0, 8>(k, a) vs _mm512_roundscale_round_pd::<0, 8>(a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_roundscale_round_pd_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_roundscale_round_pd_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ss_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ss::<0>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ss::<0>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ss() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ss_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ss_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ss::<0>(
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0, 2.0, -3.0]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ss::<0>(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ss_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ss_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ss_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ss::<0>(
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0, 300.0, 400.0]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ss::<0>(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ss_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ss_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ss_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ss::<0>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ss::<0>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ss_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ss_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ss_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ss::<0>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ss::<0>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ss_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ss_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ss_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ss::<0>(
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ss::<0>(create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ss_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ss_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ss_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ss::<0>(
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ss::<0>(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ss_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ss_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ss_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ss::<0>(
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ss::<0>(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ss_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ss_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ss_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ss::<0>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ss::<0>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ss_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ss_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ss_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ss::<0>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ss::<0>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ss_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ss_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ss_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ss::<1>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ss::<1>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ss::<1>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ss_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ss_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ss_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ss::<255>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ss::<255>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ss::<255>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ss_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ss_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ss_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ss::<31>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ss::<31>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ss::<31>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ss_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ss_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_ss_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_ss::<32>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_ss::<32>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_ss::<32>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_ss_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_ss_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ss_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ss::<0>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
            create__m128_from([9.0, 10.0, 11.0, 12.0]),
        ));
        check_float_array_equality(&result, &[9.0, 6.0, 7.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ss::<0>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128_from([5.0, 6.0, 7.0, 8.0]), create__m128_from([9.0, 10.0, 11.0, 12.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ss::<0>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ss() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ss_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ss_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ss::<0>(
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__mmask8_from(0b01010101),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
            create__m128_from([20.0f32, 19.0f32, 22.0f32, 17.0f32]),
        ));
        check_float_array_equality(&result, &[20.0, 9.0, 12.0, 7.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ss::<0>(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__mmask8_from(0b01010101), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]), create__m128_from([20.0f32, 19.0f32, 22.0f32, 17.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ss::<0>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ss_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ss_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ss_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ss::<0>(
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__mmask8_from(0b01010101),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
            create__m128_from([120.0f32, 220.0f32, 320.0f32, 420.0f32]),
        ));
        check_float_array_equality(&result, &[120.0, 210.0, 310.0, 410.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ss::<0>(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__mmask8_from(0b01010101), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]), create__m128_from([120.0f32, 220.0f32, 320.0f32, 420.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ss::<0>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ss_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ss_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ss_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ss::<0>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ss::<0>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ss::<0>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ss_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ss_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ss_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ss::<0>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ss::<0>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ss::<0>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ss_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ss_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ss_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ss::<0>(
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ss::<0>(create__m128_from([0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ss::<0>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ss_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ss_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ss_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ss::<0>(
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ss::<0>(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__mmask8_from(0b01010101), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ss::<0>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ss_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ss_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ss_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ss::<0>(
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ss::<0>(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ss::<0>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ss_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ss_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ss_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ss::<0>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ss::<0>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ss::<0>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ss_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ss_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ss_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ss::<0>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ss::<0>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ss::<0>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ss_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ss_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ss_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ss::<1>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
            create__m128_from([9.0, 10.0, 11.0, 12.0]),
        ));
        check_float_array_equality(&result, &[9.0, 6.0, 7.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ss::<1>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128_from([5.0, 6.0, 7.0, 8.0]), create__m128_from([9.0, 10.0, 11.0, 12.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ss::<1>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ss_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ss_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ss_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ss::<255>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
            create__m128_from([9.0, 10.0, 11.0, 12.0]),
        ));
        check_float_array_equality(&result, &[9.0, 6.0, 7.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ss::<255>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128_from([5.0, 6.0, 7.0, 8.0]), create__m128_from([9.0, 10.0, 11.0, 12.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ss::<255>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ss_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ss_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ss_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ss::<31>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
            create__m128_from([9.0, 10.0, 11.0, 12.0]),
        ));
        check_float_array_equality(&result, &[9.0, 6.0, 7.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ss::<31>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128_from([5.0, 6.0, 7.0, 8.0]), create__m128_from([9.0, 10.0, 11.0, 12.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ss::<31>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ss_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ss_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_ss_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_ss::<32>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
            create__m128_from([9.0, 10.0, 11.0, 12.0]),
        ));
        check_float_array_equality(&result, &[9.0, 6.0, 7.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_ss::<32>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128_from([5.0, 6.0, 7.0, 8.0]), create__m128_from([9.0, 10.0, 11.0, 12.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_ss::<32>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_ss_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_ss_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ss_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ss::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ss::<0>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ss::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ss() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ss_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ss_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ss::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0, 2.0, -3.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ss::<0>(create__mmask8_from(0b01010101), create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ss::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ss_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ss_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ss_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ss::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0, 300.0, 400.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ss::<0>(create__mmask8_from(0b01010101), create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ss::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ss_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ss_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ss_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ss::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ss::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ss::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ss_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ss_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ss_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ss::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ss::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ss::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ss_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ss_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ss_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ss::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ss::<0>(create__mmask8_from(0b01010101), create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ss::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ss_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ss_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ss_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ss::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ss::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ss::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ss_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ss_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ss_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ss::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ss::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ss::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ss_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ss_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ss_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ss::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ss::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ss::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ss_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ss_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ss_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ss::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ss::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ss::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ss_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ss_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ss_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ss::<1>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ss::<1>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_ss::<1>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ss_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ss_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ss_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ss::<255>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ss::<255>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_ss::<255>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ss_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ss_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ss_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ss::<31>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ss::<31>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_ss::<31>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ss_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ss_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_ss_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_ss::<32>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_ss::<32>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_ss::<32>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_ss_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_ss_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_sd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_sd::<0>(
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_roundscale_sd::<0>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_sd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_sd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_sd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_sd::<0>(
            create__m128d_from([0.0f64, -1.0f64]),
            create__m128d_from([10.0f64, 9.0f64]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_roundscale_sd::<0>(create__m128d_from([0.0f64, -1.0f64]), create__m128d_from([10.0f64, 9.0f64]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_sd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_sd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_sd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_sd::<0>(
            create__m128d_from([100.0f64, 200.0f64]),
            create__m128d_from([110.0f64, 210.0f64]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_sd::<0>(create__m128d_from([100.0f64, 200.0f64]), create__m128d_from([110.0f64, 210.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_sd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_sd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_sd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_sd::<0>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_sd::<0>(create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_sd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_sd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_sd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_sd::<0>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_sd::<0>(create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_sd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_sd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_sd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_sd::<0>(
            create__m128d_from([0.0, 0.0]),
            create__m128d_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_roundscale_sd::<0>(create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_sd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_sd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_sd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_sd::<0>(
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_sd::<0>(create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_sd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_sd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_sd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_sd::<0>(
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_sd::<0>(create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_sd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_sd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_sd_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_sd::<0>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_sd::<0>(create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_sd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_sd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_sd_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_sd::<0>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_sd::<0>(create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_sd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_sd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_sd_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_sd::<1>(
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_roundscale_sd::<1>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_sd::<1>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_sd_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_sd_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_sd_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_sd::<255>(
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_roundscale_sd::<255>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_sd::<255>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_sd_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_sd_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_sd_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_sd::<31>(
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_roundscale_sd::<31>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_sd::<31>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_sd_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_sd_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_sd_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_sd::<32>(
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_roundscale_sd::<32>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_sd::<32>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_sd_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_sd_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_sd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_sd::<0>(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([3.0, 4.0]),
            create__m128d_from([5.0, 6.0]),
        ));
        check_float_array_equality(&result, &[5.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_sd::<0>(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128d_from([3.0, 4.0]), create__m128d_from([5.0, 6.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_sd::<0>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_sd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_sd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_sd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_sd::<0>(
            create__m128d_from([0.0f64, -1.0f64]),
            create__mmask8_from(0b01010101),
            create__m128d_from([10.0f64, 9.0f64]),
            create__m128d_from([20.0f64, 19.0f64]),
        ));
        check_float_array_equality(&result, &[20.0, 9.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_sd::<0>(create__m128d_from([0.0f64, -1.0f64]), create__mmask8_from(0b01010101), create__m128d_from([10.0f64, 9.0f64]), create__m128d_from([20.0f64, 19.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_sd::<0>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_sd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_sd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_sd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_sd::<0>(
            create__m128d_from([100.0f64, 200.0f64]),
            create__mmask8_from(0b01010101),
            create__m128d_from([110.0f64, 210.0f64]),
            create__m128d_from([120.0f64, 220.0f64]),
        ));
        check_float_array_equality(&result, &[120.0, 210.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_sd::<0>(create__m128d_from([100.0f64, 200.0f64]), create__mmask8_from(0b01010101), create__m128d_from([110.0f64, 210.0f64]), create__m128d_from([120.0f64, 220.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_sd::<0>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_sd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_sd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_sd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_sd::<0>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_sd::<0>(create__m128d_from([f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_sd::<0>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_sd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_sd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_sd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_sd::<0>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_sd::<0>(create__m128d_from([f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_sd::<0>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_sd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_sd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_sd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_sd::<0>(
            create__m128d_from([0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0, 0.0]),
            create__m128d_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_sd::<0>(create__m128d_from([0.0, 0.0]), create__mmask8_from(0b01010101), create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_sd::<0>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_sd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_sd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_sd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_sd::<0>(
            create__m128d_from([f64::NAN, f64::NAN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_sd::<0>(create__m128d_from([f64::NAN, f64::NAN]), create__mmask8_from(0b01010101), create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_sd::<0>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_sd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_sd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_sd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_sd::<0>(
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_sd::<0>(create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__mmask8_from(0b01010101), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_sd::<0>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_sd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_sd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_sd_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_sd::<0>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([1.0, 2.0]),
        ));
        check_float_array_equality(&result, &[1.0, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_sd::<0>(create__m128d_from([f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_sd::<0>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_sd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_sd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_sd_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_sd::<0>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([1.0, 2.0]),
        ));
        check_float_array_equality(&result, &[1.0, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_sd::<0>(create__m128d_from([f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_sd::<0>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_sd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_sd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_sd_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_sd::<1>(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([3.0, 4.0]),
            create__m128d_from([5.0, 6.0]),
        ));
        check_float_array_equality(&result, &[5.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_sd::<1>(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128d_from([3.0, 4.0]), create__m128d_from([5.0, 6.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_sd::<1>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_sd_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_sd_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_sd_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_sd::<255>(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([3.0, 4.0]),
            create__m128d_from([5.0, 6.0]),
        ));
        check_float_array_equality(&result, &[5.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_sd::<255>(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128d_from([3.0, 4.0]), create__m128d_from([5.0, 6.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_sd::<255>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_sd_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_sd_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_sd_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_sd::<31>(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([3.0, 4.0]),
            create__m128d_from([5.0, 6.0]),
        ));
        check_float_array_equality(&result, &[5.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_sd::<31>(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128d_from([3.0, 4.0]), create__m128d_from([5.0, 6.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_sd::<31>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_sd_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_sd_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_sd_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_sd::<32>(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([3.0, 4.0]),
            create__m128d_from([5.0, 6.0]),
        ));
        check_float_array_equality(&result, &[5.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_sd::<32>(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128d_from([3.0, 4.0]), create__m128d_from([5.0, 6.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_sd::<32>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_sd_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_sd_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_sd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_sd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_sd::<0>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_sd::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_sd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_sd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_sd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_sd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0f64, -1.0f64]),
            create__m128d_from([10.0f64, 9.0f64]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_sd::<0>(create__mmask8_from(0b01010101), create__m128d_from([0.0f64, -1.0f64]), create__m128d_from([10.0f64, 9.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_sd::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_sd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_sd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_sd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_sd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([100.0f64, 200.0f64]),
            create__m128d_from([110.0f64, 210.0f64]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_sd::<0>(create__mmask8_from(0b01010101), create__m128d_from([100.0f64, 200.0f64]), create__m128d_from([110.0f64, 210.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_sd::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_sd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_sd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_sd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_sd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_sd::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_sd::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_sd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_sd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_sd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_sd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_sd::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_sd::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_sd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_sd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_sd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_sd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0, 0.0]),
            create__m128d_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_sd::<0>(create__mmask8_from(0b01010101), create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_sd::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_sd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_sd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_sd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_sd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_sd::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_sd::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_sd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_sd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_sd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_sd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_sd::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_sd::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_sd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_sd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_sd_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_sd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_sd::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_sd::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_sd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_sd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_sd_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_sd::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_sd::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_sd::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_sd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_sd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_sd_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_sd::<1>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_sd::<1>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_sd::<1>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_sd_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_sd_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_sd_imm_255_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_sd::<255>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_sd::<255>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_sd::<255>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_sd_imm_255() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_sd_imm_255_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_sd_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_sd::<31>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_sd::<31>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_sd::<31>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_sd_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_sd_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_sd_imm_32_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_sd::<32>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_sd::<32>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_roundscale_sd::<32>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_sd_imm_32() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_sd_imm_32_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_ss_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_round_ss::<0, 8>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_ss::<0, 8>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_ss::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_ss() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_ss_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_ss_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_round_ss::<0, 8>(
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0, 2.0, -3.0]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_ss::<0, 8>(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_ss::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_ss_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_ss_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_ss_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_round_ss::<0, 8>(
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0, 300.0, 400.0]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_ss::<0, 8>(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_ss::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_ss_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_ss_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_ss_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_round_ss::<0, 8>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_ss::<0, 8>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_ss::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_ss_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_ss_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_ss_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_round_ss::<0, 8>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_ss::<0, 8>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_ss::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_ss_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_ss_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_ss_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_round_ss::<0, 8>(
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_ss::<0, 8>(create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_ss::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_ss_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_ss_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_ss_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_round_ss::<0, 8>(
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_ss::<0, 8>(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_ss::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_ss_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_ss_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_ss_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_round_ss::<0, 8>(
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_ss::<0, 8>(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_ss::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_ss_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_ss_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_ss_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_round_ss::<0, 8>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_ss::<0, 8>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_ss::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_ss_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_ss_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_ss_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_roundscale_round_ss::<0, 8>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_ss::<0, 8>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_ss::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_ss_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_ss_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_ss_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_round_ss::<0, 8>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
            create__m128_from([9.0, 10.0, 11.0, 12.0]),
        ));
        check_float_array_equality(&result, &[9.0, 6.0, 7.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_ss::<0, 8>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128_from([5.0, 6.0, 7.0, 8.0]), create__m128_from([9.0, 10.0, 11.0, 12.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_ss::<0, 8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_ss() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_ss_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_ss_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_round_ss::<0, 8>(
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__mmask8_from(0b01010101),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
            create__m128_from([20.0f32, 19.0f32, 22.0f32, 17.0f32]),
        ));
        check_float_array_equality(&result, &[20.0, 9.0, 12.0, 7.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_ss::<0, 8>(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__mmask8_from(0b01010101), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]), create__m128_from([20.0f32, 19.0f32, 22.0f32, 17.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_ss::<0, 8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_ss_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_ss_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_ss_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_round_ss::<0, 8>(
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__mmask8_from(0b01010101),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
            create__m128_from([120.0f32, 220.0f32, 320.0f32, 420.0f32]),
        ));
        check_float_array_equality(&result, &[120.0, 210.0, 310.0, 410.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_ss::<0, 8>(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__mmask8_from(0b01010101), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]), create__m128_from([120.0f32, 220.0f32, 320.0f32, 420.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_ss::<0, 8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_ss_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_ss_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_ss_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_round_ss::<0, 8>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_ss::<0, 8>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_ss::<0, 8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_ss_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_ss_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_ss_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_round_ss::<0, 8>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_ss::<0, 8>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_ss::<0, 8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_ss_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_ss_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_ss_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_round_ss::<0, 8>(
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_ss::<0, 8>(create__m128_from([0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_ss::<0, 8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_ss_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_ss_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_ss_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_round_ss::<0, 8>(
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_ss::<0, 8>(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__mmask8_from(0b01010101), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_ss::<0, 8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_ss_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_ss_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_ss_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_round_ss::<0, 8>(
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_ss::<0, 8>(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_ss::<0, 8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_ss_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_ss_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_ss_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_round_ss::<0, 8>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_ss::<0, 8>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_ss::<0, 8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_ss_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_ss_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_ss_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_roundscale_round_ss::<0, 8>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_ss::<0, 8>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_ss::<0, 8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_ss_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_ss_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_ss_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_round_ss::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_ss::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_ss::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_ss() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_ss_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_ss_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_round_ss::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0, 2.0, -3.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_ss::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_ss::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_ss_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_ss_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_ss_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_round_ss::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0, 300.0, 400.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_ss::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_ss::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_ss_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_ss_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_ss_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_round_ss::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_ss::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_ss::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_ss_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_ss_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_ss_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_round_ss::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_ss::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_ss::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_ss_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_ss_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_ss_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_round_ss::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_ss::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_ss::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_ss_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_ss_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_ss_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_round_ss::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_ss::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_ss::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_ss_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_ss_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_ss_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_round_ss::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_ss::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_ss::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_ss_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_ss_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_ss_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_round_ss::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_ss::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_ss::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_ss_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_ss_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_ss_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_roundscale_round_ss::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_ss::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_ss::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_ss_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_ss_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_sd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_round_sd::<0, 8>(
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_roundscale_round_sd::<0, 8>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_sd::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_sd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_sd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_sd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_round_sd::<0, 8>(
            create__m128d_from([0.0f64, -1.0f64]),
            create__m128d_from([10.0f64, 9.0f64]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_sd::<0, 8>(create__m128d_from([0.0f64, -1.0f64]), create__m128d_from([10.0f64, 9.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_sd::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_sd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_sd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_sd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_round_sd::<0, 8>(
            create__m128d_from([100.0f64, 200.0f64]),
            create__m128d_from([110.0f64, 210.0f64]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_sd::<0, 8>(create__m128d_from([100.0f64, 200.0f64]), create__m128d_from([110.0f64, 210.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_sd::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_sd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_sd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_sd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_round_sd::<0, 8>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_sd::<0, 8>(create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_sd::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_sd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_sd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_sd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_round_sd::<0, 8>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_sd::<0, 8>(create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_sd::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_sd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_sd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_sd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_round_sd::<0, 8>(
            create__m128d_from([0.0, 0.0]),
            create__m128d_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_roundscale_round_sd::<0, 8>(create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_sd::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_sd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_sd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_sd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_round_sd::<0, 8>(
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_sd::<0, 8>(create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_sd::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_sd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_sd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_sd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_round_sd::<0, 8>(
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_sd::<0, 8>(create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_sd::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_sd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_sd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_sd_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_round_sd::<0, 8>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_sd::<0, 8>(create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_sd::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_sd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_sd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_roundscale_round_sd_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_roundscale_round_sd::<0, 8>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_roundscale_round_sd::<0, 8>(create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_roundscale_round_sd::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_roundscale_round_sd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_roundscale_round_sd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_sd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_round_sd::<0, 8>(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([3.0, 4.0]),
            create__m128d_from([5.0, 6.0]),
        ));
        check_float_array_equality(&result, &[5.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_sd::<0, 8>(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128d_from([3.0, 4.0]), create__m128d_from([5.0, 6.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_sd::<0, 8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_sd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_sd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_sd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_round_sd::<0, 8>(
            create__m128d_from([0.0f64, -1.0f64]),
            create__mmask8_from(0b01010101),
            create__m128d_from([10.0f64, 9.0f64]),
            create__m128d_from([20.0f64, 19.0f64]),
        ));
        check_float_array_equality(&result, &[20.0, 9.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_sd::<0, 8>(create__m128d_from([0.0f64, -1.0f64]), create__mmask8_from(0b01010101), create__m128d_from([10.0f64, 9.0f64]), create__m128d_from([20.0f64, 19.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_sd::<0, 8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_sd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_sd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_sd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_round_sd::<0, 8>(
            create__m128d_from([100.0f64, 200.0f64]),
            create__mmask8_from(0b01010101),
            create__m128d_from([110.0f64, 210.0f64]),
            create__m128d_from([120.0f64, 220.0f64]),
        ));
        check_float_array_equality(&result, &[120.0, 210.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_sd::<0, 8>(create__m128d_from([100.0f64, 200.0f64]), create__mmask8_from(0b01010101), create__m128d_from([110.0f64, 210.0f64]), create__m128d_from([120.0f64, 220.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_sd::<0, 8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_sd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_sd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_sd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_round_sd::<0, 8>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_sd::<0, 8>(create__m128d_from([f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_sd::<0, 8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_sd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_sd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_sd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_round_sd::<0, 8>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_sd::<0, 8>(create__m128d_from([f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_sd::<0, 8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_sd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_sd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_sd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_round_sd::<0, 8>(
            create__m128d_from([0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0, 0.0]),
            create__m128d_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_sd::<0, 8>(create__m128d_from([0.0, 0.0]), create__mmask8_from(0b01010101), create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_sd::<0, 8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_sd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_sd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_sd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_round_sd::<0, 8>(
            create__m128d_from([f64::NAN, f64::NAN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_sd::<0, 8>(create__m128d_from([f64::NAN, f64::NAN]), create__mmask8_from(0b01010101), create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_sd::<0, 8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_sd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_sd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_sd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_round_sd::<0, 8>(
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_sd::<0, 8>(create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__mmask8_from(0b01010101), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_sd::<0, 8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_sd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_sd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_sd_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_round_sd::<0, 8>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([1.0, 2.0]),
        ));
        check_float_array_equality(&result, &[1.0, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_sd::<0, 8>(create__m128d_from([f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_sd::<0, 8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_sd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_sd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_roundscale_round_sd_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_roundscale_round_sd::<0, 8>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([1.0, 2.0]),
        ));
        check_float_array_equality(&result, &[1.0, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_roundscale_round_sd::<0, 8>(create__m128d_from([f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_roundscale_round_sd::<0, 8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_roundscale_round_sd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_roundscale_round_sd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_sd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_round_sd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_sd::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_sd::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_sd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_sd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_sd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_round_sd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0f64, -1.0f64]),
            create__m128d_from([10.0f64, 9.0f64]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_sd::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([0.0f64, -1.0f64]), create__m128d_from([10.0f64, 9.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_sd::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_sd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_sd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_sd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_round_sd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([100.0f64, 200.0f64]),
            create__m128d_from([110.0f64, 210.0f64]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_sd::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([100.0f64, 200.0f64]), create__m128d_from([110.0f64, 210.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_sd::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_sd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_sd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_sd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_round_sd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_sd::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_sd::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_sd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_sd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_sd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_round_sd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_sd::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_sd::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_sd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_sd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_sd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_round_sd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0, 0.0]),
            create__m128d_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_sd::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_sd::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_sd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_sd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_sd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_round_sd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_sd::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_sd::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_sd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_sd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_sd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_round_sd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_sd::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_sd::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_sd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_sd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_sd_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_round_sd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_sd::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_sd::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_sd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_sd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_roundscale_round_sd_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_roundscale_round_sd::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_roundscale_round_sd::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_roundscale_round_sd::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_roundscale_round_sd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_roundscale_round_sd_asym_max_min_impl() }
}
