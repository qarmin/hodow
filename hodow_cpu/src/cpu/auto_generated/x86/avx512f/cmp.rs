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
fn test_x86_avx512f_mm512_cmp_ps_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_ps_mask::<0>(
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_ps_mask::<0>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_ps_mask::<0>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_ps_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_ps_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_ps_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_ps_mask::<0>(
            create__m512_from([
                0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32,
                4.0f32, -5.0f32, 6.0f32, -7.0f32,
            ]),
            create__m512_from([
                10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32, 10.0f32, 9.0f32, 12.0f32, 7.0f32,
                14.0f32, 5.0f32, 16.0f32, 3.0f32,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_ps_mask::<0>(create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]), create__m512_from([10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32, 10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_ps_mask::<0>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_ps_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_ps_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_ps_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_ps_mask::<0>(
            create__m512_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32,
                1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32,
            ]),
            create__m512_from([
                110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32, 910.0f32, 1010.0f32,
                1110.0f32, 1210.0f32, 1310.0f32, 1410.0f32, 1510.0f32, 1610.0f32,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_ps_mask::<0>(create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]), create__m512_from([110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32, 910.0f32, 1010.0f32, 1110.0f32, 1210.0f32, 1310.0f32, 1410.0f32, 1510.0f32, 1610.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_ps_mask::<0>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_ps_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_ps_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_ps_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_ps_mask::<0>(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_ps_mask::<0>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_ps_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_ps_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_ps_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_ps_mask::<0>(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_ps_mask::<0>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_ps_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_ps_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_ps_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_ps_mask::<0>(
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_ps_mask::<0>(create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_ps_mask::<0>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_ps_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_ps_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_ps_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_ps_mask::<0>(create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_ps_mask::<0>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_ps_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_ps_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_ps_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_ps_mask::<0>(create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_ps_mask::<0>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_ps_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_ps_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_ps_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_ps_mask::<0>(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_ps_mask::<0>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_ps_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_ps_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_ps_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_ps_mask::<0>(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_ps_mask::<0>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_ps_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_ps_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_ps_mask_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_ps_mask::<1>(
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_ps_mask::<1>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_ps_mask::<1>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_ps_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_ps_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_ps_mask_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_ps_mask::<31>(
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_ps_mask::<31>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_ps_mask::<31>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_ps_mask_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_ps_mask_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_ps_mask_imm_15_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_ps_mask::<15>(
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_ps_mask::<15>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_ps_mask::<15>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_ps_mask_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_ps_mask_imm_15_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_ps_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_ps_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_ps_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_ps_mask::<0>(create_random__mmask16(), create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_ps_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_ps_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_ps_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_ps_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32,
                4.0f32, -5.0f32, 6.0f32, -7.0f32,
            ]),
            create__m512_from([
                10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32, 10.0f32, 9.0f32, 12.0f32, 7.0f32,
                14.0f32, 5.0f32, 16.0f32, 3.0f32,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_ps_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]), create__m512_from([10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32, 10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_ps_mask::<0>(create_random__mmask16(), create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_ps_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_ps_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_ps_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_ps_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32,
                1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32,
            ]),
            create__m512_from([
                110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32, 910.0f32, 1010.0f32,
                1110.0f32, 1210.0f32, 1310.0f32, 1410.0f32, 1510.0f32, 1610.0f32,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_ps_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]), create__m512_from([110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32, 910.0f32, 1010.0f32, 1110.0f32, 1210.0f32, 1310.0f32, 1410.0f32, 1510.0f32, 1610.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_ps_mask::<0>(create_random__mmask16(), create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_ps_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_ps_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_ps_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_ps_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_ps_mask::<0>(create_random__mmask16(), create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_ps_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_ps_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_ps_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_ps_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_ps_mask::<0>(create_random__mmask16(), create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_ps_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_ps_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_ps_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_ps_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_ps_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_ps_mask::<0>(create_random__mmask16(), create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_ps_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_ps_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_ps_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_ps_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_ps_mask::<0>(create_random__mmask16(), create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_ps_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_ps_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_ps_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_ps_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_ps_mask::<0>(create_random__mmask16(), create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_ps_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_ps_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_ps_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_ps_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_ps_mask::<0>(create_random__mmask16(), create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_ps_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_ps_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_ps_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_ps_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_ps_mask::<0>(create_random__mmask16(), create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_ps_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_ps_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_ps_mask_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_ps_mask::<1>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_ps_mask::<1>(create__mmask16_from(0b0101010101010101), create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_ps_mask::<1>(create_random__mmask16(), create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_ps_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_ps_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_ps_mask_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_ps_mask::<31>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_ps_mask::<31>(create__mmask16_from(0b0101010101010101), create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_ps_mask::<31>(create_random__mmask16(), create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_ps_mask_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_ps_mask_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_ps_mask_imm_15_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_ps_mask::<15>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_ps_mask::<15>(create__mmask16_from(0b0101010101010101), create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_ps_mask::<15>(create_random__mmask16(), create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_ps_mask_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_ps_mask_imm_15_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_ps_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ]);
        let b = create__m512_from([
            17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
        ]);
        let k1 = create__mmask16_from(0b0101010101010101);
        let masked = _mm512_mask_cmp_ps_mask::<0>(k1, a, b);
        let plain = _mm512_cmp_ps_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_cmp_ps_mask::<0>(k1, a, b) vs _mm512_cmp_ps_mask::<0>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_ps_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_ps_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_ps_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_ps_mask::<0>(
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_ps_mask::<0>(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_ps_mask::<0>(create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_ps_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_ps_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_ps_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_ps_mask::<0>(
            create__m256_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]),
            create__m256_from([10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_ps_mask::<0>(create__m256_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]), create__m256_from([10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_ps_mask::<0>(create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_ps_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_ps_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_ps_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_ps_mask::<0>(
            create__m256_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32,
            ]),
            create__m256_from([
                110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_ps_mask::<0>(create__m256_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32]), create__m256_from([110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_ps_mask::<0>(create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_ps_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_ps_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_ps_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_ps_mask::<0>(create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_ps_mask::<0>(create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_ps_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_ps_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_ps_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_ps_mask::<0>(create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_ps_mask::<0>(create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_ps_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_ps_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_ps_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_ps_mask::<0>(
            create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_ps_mask::<0>(create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_ps_mask::<0>(create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_ps_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_ps_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_ps_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_ps_mask::<0>(create__m256_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m256_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_ps_mask::<0>(create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_ps_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_ps_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_ps_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_ps_mask::<0>(create__m256_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m256_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_ps_mask::<0>(create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_ps_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_ps_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_ps_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_ps_mask::<0>(create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_ps_mask::<0>(create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_ps_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_ps_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_ps_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_ps_mask::<0>(create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_ps_mask::<0>(create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_ps_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_ps_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_ps_mask_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_ps_mask::<1>(
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_ps_mask::<1>(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_ps_mask::<1>(create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_ps_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_ps_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_ps_mask_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_ps_mask::<31>(
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_ps_mask::<31>(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_ps_mask::<31>(create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_ps_mask_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_ps_mask_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_ps_mask_imm_15_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_ps_mask::<15>(
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_ps_mask::<15>(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_ps_mask::<15>(create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_ps_mask_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_ps_mask_imm_15_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_ps_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_ps_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_ps_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_ps_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_ps_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_ps_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]),
            create__m256_from([10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m256_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]), create__m256_from([10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_ps_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_ps_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_ps_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_ps_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32,
            ]),
            create__m256_from([
                110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m256_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32]), create__m256_from([110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_ps_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_ps_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_ps_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_ps_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_ps_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_ps_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_ps_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_ps_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_ps_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_ps_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_ps_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_ps_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_ps_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m256_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m256_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_ps_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_ps_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_ps_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m256_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m256_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_ps_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_ps_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_ps_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_ps_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_ps_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_ps_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_ps_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_ps_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_ps_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_ps_mask_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_ps_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_ps_mask::<1>(create__mmask8_from(0b01010101), create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_ps_mask::<1>(create_random__mmask8(), create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_ps_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_ps_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_ps_mask_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_ps_mask::<31>(
            create__mmask8_from(0b01010101),
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_ps_mask::<31>(create__mmask8_from(0b01010101), create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_cmp_ps_mask::<31>(create_random__mmask8(), create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_ps_mask_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_ps_mask_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_ps_mask_imm_15_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_ps_mask::<15>(
            create__mmask8_from(0b01010101),
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_ps_mask::<15>(create__mmask8_from(0b01010101), create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_cmp_ps_mask::<15>(create_random__mmask8(), create_random__m256(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_ps_mask_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_ps_mask_imm_15_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_ps_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let b = create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm256_mask_cmp_ps_mask::<0>(k1, a, b);
        let plain = _mm256_cmp_ps_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_mask_cmp_ps_mask::<0>(k1, a, b) vs _mm256_cmp_ps_mask::<0>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_ps_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_ps_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ps_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_ps_mask::<0>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ps_mask::<0>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ps_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ps_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ps_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ps_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_ps_mask::<0>(
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ps_mask::<0>(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ps_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ps_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ps_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ps_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_ps_mask::<0>(
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ps_mask::<0>(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ps_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ps_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ps_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ps_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_ps_mask::<0>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ps_mask::<0>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ps_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ps_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ps_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ps_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_ps_mask::<0>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ps_mask::<0>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ps_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ps_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ps_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ps_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_ps_mask::<0>(
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ps_mask::<0>(create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ps_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ps_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ps_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ps_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_ps_mask::<0>(
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ps_mask::<0>(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ps_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ps_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ps_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ps_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_ps_mask::<0>(
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ps_mask::<0>(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ps_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ps_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ps_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ps_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_ps_mask::<0>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ps_mask::<0>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ps_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ps_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ps_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ps_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_ps_mask::<0>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ps_mask::<0>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ps_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ps_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ps_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ps_mask_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_ps_mask::<1>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ps_mask::<1>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ps_mask::<1>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ps_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ps_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ps_mask_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_ps_mask::<31>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ps_mask::<31>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ps_mask::<31>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ps_mask_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ps_mask_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ps_mask_imm_15_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_ps_mask::<15>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ps_mask::<15>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ps_mask::<15>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ps_mask_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ps_mask_imm_15_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ps_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_ps_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ps_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ps_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ps_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_ps_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ps_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ps_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ps_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_ps_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ps_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ps_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ps_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_ps_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ps_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ps_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ps_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_ps_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ps_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ps_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ps_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_ps_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ps_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ps_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ps_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_ps_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ps_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ps_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ps_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_ps_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ps_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ps_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ps_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_ps_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ps_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ps_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ps_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_ps_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ps_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ps_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ps_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ps_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ps_mask_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_ps_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ps_mask::<1>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ps_mask::<1>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ps_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ps_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ps_mask_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_ps_mask::<31>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ps_mask::<31>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ps_mask::<31>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ps_mask_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ps_mask_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ps_mask_imm_15_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_ps_mask::<15>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ps_mask::<15>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ps_mask::<15>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ps_mask_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ps_mask_imm_15_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ps_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m128_from([1.0, 2.0, 3.0, 4.0]);
        let b = create__m128_from([5.0, 6.0, 7.0, 8.0]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm_mask_cmp_ps_mask::<0>(k1, a, b);
        let plain = _mm_cmp_ps_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(e, "_mm_mask_cmp_ps_mask::<0>(k1, a, b) vs _mm_cmp_ps_mask::<0>(a, b)")
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ps_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ps_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_ps_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_ps_mask::<0, 8>(
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_ps_mask::<0, 8>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_ps_mask::<0, 8>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_ps_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_ps_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_ps_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_ps_mask::<0, 8>(
            create__m512_from([
                0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32,
                4.0f32, -5.0f32, 6.0f32, -7.0f32,
            ]),
            create__m512_from([
                10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32, 10.0f32, 9.0f32, 12.0f32, 7.0f32,
                14.0f32, 5.0f32, 16.0f32, 3.0f32,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_ps_mask::<0, 8>(create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]), create__m512_from([10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32, 10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_ps_mask::<0, 8>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_ps_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_ps_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_ps_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_ps_mask::<0, 8>(
            create__m512_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32,
                1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32,
            ]),
            create__m512_from([
                110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32, 910.0f32, 1010.0f32,
                1110.0f32, 1210.0f32, 1310.0f32, 1410.0f32, 1510.0f32, 1610.0f32,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_ps_mask::<0, 8>(create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]), create__m512_from([110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32, 910.0f32, 1010.0f32, 1110.0f32, 1210.0f32, 1310.0f32, 1410.0f32, 1510.0f32, 1610.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_ps_mask::<0, 8>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_ps_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_ps_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_ps_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_ps_mask::<0, 8>(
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
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_ps_mask::<0, 8>(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_ps_mask::<0, 8>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_ps_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_ps_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_ps_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_ps_mask::<0, 8>(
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
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_ps_mask::<0, 8>(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_ps_mask::<0, 8>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_ps_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_ps_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_ps_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_ps_mask::<0, 8>(
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_ps_mask::<0, 8>(create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_ps_mask::<0, 8>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_ps_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_ps_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_ps_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_ps_mask::<0, 8>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_ps_mask::<0, 8>(create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_ps_mask::<0, 8>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_ps_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_ps_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_ps_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_ps_mask::<0, 8>(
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
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_ps_mask::<0, 8>(create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_ps_mask::<0, 8>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_ps_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_ps_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_ps_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_ps_mask::<0, 8>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_ps_mask::<0, 8>(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_ps_mask::<0, 8>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_ps_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_ps_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_ps_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_ps_mask::<0, 8>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_ps_mask::<0, 8>(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_ps_mask::<0, 8>(create_random__m512(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_ps_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_ps_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_ps_mask::<0, 8>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_ps_mask::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_ps_mask::<0, 8>(
                create_random__mmask16(),
                create_random__m512(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_ps_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_ps_mask::<0, 8>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32,
                4.0f32, -5.0f32, 6.0f32, -7.0f32,
            ]),
            create__m512_from([
                10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32, 10.0f32, 9.0f32, 12.0f32, 7.0f32,
                14.0f32, 5.0f32, 16.0f32, 3.0f32,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_ps_mask::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]), create__m512_from([10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32, 10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_ps_mask::<0, 8>(
                create_random__mmask16(),
                create_random__m512(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_ps_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_ps_mask::<0, 8>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32,
                1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32,
            ]),
            create__m512_from([
                110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32, 910.0f32, 1010.0f32,
                1110.0f32, 1210.0f32, 1310.0f32, 1410.0f32, 1510.0f32, 1610.0f32,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_ps_mask::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]), create__m512_from([110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32, 910.0f32, 1010.0f32, 1110.0f32, 1210.0f32, 1310.0f32, 1410.0f32, 1510.0f32, 1610.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_ps_mask::<0, 8>(
                create_random__mmask16(),
                create_random__m512(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_ps_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_ps_mask::<0, 8>(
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
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_ps_mask::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_ps_mask::<0, 8>(
                create_random__mmask16(),
                create_random__m512(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_ps_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_ps_mask::<0, 8>(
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
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_ps_mask::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_ps_mask::<0, 8>(
                create_random__mmask16(),
                create_random__m512(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_ps_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_ps_mask::<0, 8>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_ps_mask::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_ps_mask::<0, 8>(
                create_random__mmask16(),
                create_random__m512(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_ps_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_ps_mask::<0, 8>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_ps_mask::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_ps_mask::<0, 8>(
                create_random__mmask16(),
                create_random__m512(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_ps_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_ps_mask::<0, 8>(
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
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_ps_mask::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_ps_mask::<0, 8>(
                create_random__mmask16(),
                create_random__m512(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_ps_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_ps_mask::<0, 8>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_ps_mask::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_ps_mask::<0, 8>(
                create_random__mmask16(),
                create_random__m512(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_ps_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_ps_mask::<0, 8>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_ps_mask::<0, 8>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_ps_mask::<0, 8>(
                create_random__mmask16(),
                create_random__m512(),
                create_random__m512(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_ps_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ]);
        let b = create__m512_from([
            17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
        ]);
        let m = create__mmask16_from(0b0101010101010101);
        let masked = _mm512_mask_cmp_round_ps_mask::<0, 8>(m, a, b);
        let plain = _mm512_cmp_round_ps_mask::<0, 8>(a, b);
        check_int_equality(masked, m & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_cmp_round_ps_mask::<0, 8>(m, a, b) vs _mm512_cmp_round_ps_mask::<0, 8>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_ps_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_ps_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_pd_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_pd_mask::<0>(
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_pd_mask::<0>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_pd_mask::<0>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_pd_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_pd_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_pd_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_pd_mask::<0>(
            create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]),
            create__m512d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64, 14.0f64, 5.0f64, 16.0f64, 3.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_pd_mask::<0>(create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]), create__m512d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64, 14.0f64, 5.0f64, 16.0f64, 3.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_pd_mask::<0>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_pd_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_pd_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_pd_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_pd_mask::<0>(
            create__m512d_from([
                100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
            ]),
            create__m512d_from([
                110.0f64, 210.0f64, 310.0f64, 410.0f64, 510.0f64, 610.0f64, 710.0f64, 810.0f64,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_pd_mask::<0>(create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]), create__m512d_from([110.0f64, 210.0f64, 310.0f64, 410.0f64, 510.0f64, 610.0f64, 710.0f64, 810.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_pd_mask::<0>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_pd_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_pd_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_pd_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_pd_mask::<0>(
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
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_pd_mask::<0>(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_pd_mask::<0>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_pd_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_pd_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_pd_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_pd_mask::<0>(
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
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_pd_mask::<0>(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_pd_mask::<0>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_pd_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_pd_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_pd_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_pd_mask::<0>(
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_pd_mask::<0>(create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_pd_mask::<0>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_pd_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_pd_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_pd_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_pd_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_pd_mask::<0>(create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]), create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_pd_mask::<0>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_pd_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_pd_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_pd_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_pd_mask::<0>(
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
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_pd_mask::<0>(create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]), create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_pd_mask::<0>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_pd_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_pd_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_pd_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_pd_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_pd_mask::<0>(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_pd_mask::<0>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_pd_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_pd_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_pd_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_pd_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_pd_mask::<0>(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_pd_mask::<0>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_pd_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_pd_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_pd_mask_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_pd_mask::<1>(
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_pd_mask::<1>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_pd_mask::<1>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_pd_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_pd_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_pd_mask_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_pd_mask::<31>(
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_pd_mask::<31>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_pd_mask::<31>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_pd_mask_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_pd_mask_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_pd_mask_imm_15_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_pd_mask::<15>(
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_pd_mask::<15>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_pd_mask::<15>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_pd_mask_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_pd_mask_imm_15_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_pd_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_pd_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_pd_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_pd_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]),
            create__m512d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64, 14.0f64, 5.0f64, 16.0f64, 3.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]), create__m512d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64, 14.0f64, 5.0f64, 16.0f64, 3.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_pd_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_pd_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_pd_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512d_from([
                100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
            ]),
            create__m512d_from([
                110.0f64, 210.0f64, 310.0f64, 410.0f64, 510.0f64, 610.0f64, 710.0f64, 810.0f64,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]), create__m512d_from([110.0f64, 210.0f64, 310.0f64, 410.0f64, 510.0f64, 610.0f64, 710.0f64, 810.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_pd_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_pd_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_pd_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_pd_mask::<0>(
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
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_pd_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_pd_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_pd_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_pd_mask::<0>(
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
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_pd_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_pd_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_pd_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_pd_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_pd_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_pd_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_pd_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]), create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_pd_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_pd_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_pd_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_pd_mask::<0>(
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
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]), create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_pd_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_pd_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_pd_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_pd_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_pd_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_pd_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_pd_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_pd_mask::<0>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_pd_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_pd_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_pd_mask_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_pd_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_pd_mask::<1>(create__mmask8_from(0b01010101), create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_pd_mask::<1>(create_random__mmask8(), create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_pd_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_pd_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_pd_mask_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_pd_mask::<31>(
            create__mmask8_from(0b01010101),
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_pd_mask::<31>(create__mmask8_from(0b01010101), create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_pd_mask::<31>(create_random__mmask8(), create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_pd_mask_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_pd_mask_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_pd_mask_imm_15_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_pd_mask::<15>(
            create__mmask8_from(0b01010101),
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_pd_mask::<15>(create__mmask8_from(0b01010101), create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cmp_pd_mask::<15>(create_random__mmask8(), create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_pd_mask_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_pd_mask_imm_15_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_pd_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let b = create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm512_mask_cmp_pd_mask::<0>(k1, a, b);
        let plain = _mm512_cmp_pd_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_cmp_pd_mask::<0>(k1, a, b) vs _mm512_cmp_pd_mask::<0>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_pd_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_pd_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_pd_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_pd_mask::<0>(
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
            create__m256d_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_pd_mask::<0>(create__m256d_from([1.0, 2.0, 3.0, 4.0]), create__m256d_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_pd_mask::<0>(create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_pd_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_pd_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_pd_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_pd_mask::<0>(
            create__m256d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64]),
            create__m256d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_pd_mask::<0>(create__m256d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64]), create__m256d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_pd_mask::<0>(create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_pd_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_pd_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_pd_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_pd_mask::<0>(
            create__m256d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64]),
            create__m256d_from([110.0f64, 210.0f64, 310.0f64, 410.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_pd_mask::<0>(create__m256d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64]), create__m256d_from([110.0f64, 210.0f64, 310.0f64, 410.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_pd_mask::<0>(create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_pd_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_pd_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_pd_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_pd_mask::<0>(
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_pd_mask::<0>(create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_pd_mask::<0>(create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_pd_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_pd_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_pd_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_pd_mask::<0>(
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_pd_mask::<0>(create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_pd_mask::<0>(create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_pd_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_pd_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_pd_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_pd_mask::<0>(
            create__m256d_from([0.0, 0.0, 0.0, 0.0]),
            create__m256d_from([0.0, 0.0, 0.0, 0.0]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_pd_mask::<0>(create__m256d_from([0.0, 0.0, 0.0, 0.0]), create__m256d_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_pd_mask::<0>(create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_pd_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_pd_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_pd_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_pd_mask::<0>(
            create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]),
            create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_pd_mask::<0>(create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]), create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_pd_mask::<0>(create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_pd_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_pd_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_pd_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_pd_mask::<0>(
            create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]),
            create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_pd_mask::<0>(create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]), create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_pd_mask::<0>(create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_pd_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_pd_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_pd_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_pd_mask::<0>(
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_pd_mask::<0>(create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_pd_mask::<0>(create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_pd_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_pd_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_pd_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_pd_mask::<0>(
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_pd_mask::<0>(create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_pd_mask::<0>(create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_pd_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_pd_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_pd_mask_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_pd_mask::<1>(
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
            create__m256d_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_pd_mask::<1>(create__m256d_from([1.0, 2.0, 3.0, 4.0]), create__m256d_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_pd_mask::<1>(create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_pd_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_pd_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_pd_mask_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_pd_mask::<31>(
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
            create__m256d_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_pd_mask::<31>(create__m256d_from([1.0, 2.0, 3.0, 4.0]), create__m256d_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_pd_mask::<31>(create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_pd_mask_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_pd_mask_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_pd_mask_imm_15_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_pd_mask::<15>(
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
            create__m256d_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_pd_mask::<15>(create__m256d_from([1.0, 2.0, 3.0, 4.0]), create__m256d_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_pd_mask::<15>(create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_pd_mask_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_pd_mask_imm_15_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_pd_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
            create__m256d_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m256d_from([1.0, 2.0, 3.0, 4.0]), create__m256d_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_pd_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_pd_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_pd_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64]),
            create__m256d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m256d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64]), create__m256d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_pd_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_pd_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_pd_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64]),
            create__m256d_from([110.0f64, 210.0f64, 310.0f64, 410.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m256d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64]), create__m256d_from([110.0f64, 210.0f64, 310.0f64, 410.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_pd_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_pd_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_pd_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_pd_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_pd_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_pd_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_pd_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_pd_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_pd_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([0.0, 0.0, 0.0, 0.0]),
            create__m256d_from([0.0, 0.0, 0.0, 0.0]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m256d_from([0.0, 0.0, 0.0, 0.0]), create__m256d_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_pd_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_pd_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_pd_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]),
            create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]), create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_pd_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_pd_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_pd_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]),
            create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]), create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_pd_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_pd_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_pd_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_pd_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_pd_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_pd_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_pd_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_pd_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_pd_mask_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_pd_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
            create__m256d_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_pd_mask::<1>(create__mmask8_from(0b01010101), create__m256d_from([1.0, 2.0, 3.0, 4.0]), create__m256d_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_cmp_pd_mask::<1>(create_random__mmask8(), create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_pd_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_pd_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_pd_mask_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_pd_mask::<31>(
            create__mmask8_from(0b01010101),
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
            create__m256d_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_pd_mask::<31>(create__mmask8_from(0b01010101), create__m256d_from([1.0, 2.0, 3.0, 4.0]), create__m256d_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_cmp_pd_mask::<31>(create_random__mmask8(), create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_pd_mask_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_pd_mask_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_pd_mask_imm_15_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_pd_mask::<15>(
            create__mmask8_from(0b01010101),
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
            create__m256d_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_pd_mask::<15>(create__mmask8_from(0b01010101), create__m256d_from([1.0, 2.0, 3.0, 4.0]), create__m256d_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm256_mask_cmp_pd_mask::<15>(create_random__mmask8(), create_random__m256d(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_pd_mask_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_pd_mask_imm_15_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_pd_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m256d_from([1.0, 2.0, 3.0, 4.0]);
        let b = create__m256d_from([5.0, 6.0, 7.0, 8.0]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm256_mask_cmp_pd_mask::<0>(k1, a, b);
        let plain = _mm256_cmp_pd_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_mask_cmp_pd_mask::<0>(k1, a, b) vs _mm256_cmp_pd_mask::<0>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_pd_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_pd_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_pd_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_pd_mask::<0>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]));
        check_int_equality(result, 0).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cmp_pd_mask::<0>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_pd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_pd_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_pd_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_pd_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_pd_mask::<0>(
            create__m128d_from([0.0f64, -1.0f64]),
            create__m128d_from([10.0f64, 9.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cmp_pd_mask::<0>(create__m128d_from([0.0f64, -1.0f64]), create__m128d_from([10.0f64, 9.0f64]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_pd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_pd_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_pd_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_pd_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_pd_mask::<0>(
            create__m128d_from([100.0f64, 200.0f64]),
            create__m128d_from([110.0f64, 210.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_pd_mask::<0>(create__m128d_from([100.0f64, 200.0f64]), create__m128d_from([110.0f64, 210.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_pd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_pd_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_pd_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_pd_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_pd_mask::<0>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_pd_mask::<0>(create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_pd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_pd_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_pd_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_pd_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_pd_mask::<0>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_pd_mask::<0>(create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_pd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_pd_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_pd_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_pd_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_pd_mask::<0>(create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]));
        check_int_equality(result, 3).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cmp_pd_mask::<0>(create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_pd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_pd_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_pd_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_pd_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_pd_mask::<0>(
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_pd_mask::<0>(create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_pd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_pd_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_pd_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_pd_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_pd_mask::<0>(
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_pd_mask::<0>(create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_pd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_pd_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_pd_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_pd_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_pd_mask::<0>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MAX, f64::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_pd_mask::<0>(create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_pd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_pd_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_pd_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_pd_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_pd_mask::<0>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MIN, f64::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_pd_mask::<0>(create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_pd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_pd_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_pd_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_pd_mask_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_pd_mask::<1>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]));
        check_int_equality(result, 3).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cmp_pd_mask::<1>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_pd_mask::<1>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_pd_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_pd_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_pd_mask_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_pd_mask::<31>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]));
        check_int_equality(result, 3).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cmp_pd_mask::<31>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_pd_mask::<31>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_pd_mask_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_pd_mask_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_pd_mask_imm_15_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_pd_mask::<15>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]));
        check_int_equality(result, 3).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cmp_pd_mask::<15>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_pd_mask::<15>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_pd_mask_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_pd_mask_imm_15_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_pd_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_pd_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_pd_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_pd_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0f64, -1.0f64]),
            create__m128d_from([10.0f64, 9.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([0.0f64, -1.0f64]), create__m128d_from([10.0f64, 9.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_pd_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_pd_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_pd_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([100.0f64, 200.0f64]),
            create__m128d_from([110.0f64, 210.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([100.0f64, 200.0f64]), create__m128d_from([110.0f64, 210.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_pd_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_pd_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_pd_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_pd_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_pd_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_pd_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_pd_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_pd_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_pd_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0, 0.0]),
            create__m128d_from([0.0, 0.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_pd_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_pd_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_pd_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_pd_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_pd_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_pd_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_pd_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_pd_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_pd_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MAX, f64::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_pd_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_pd_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_pd_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_pd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MIN, f64::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_pd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_pd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_pd_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_pd_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_pd_mask_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_pd_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_pd_mask::<1>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_pd_mask::<1>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_pd_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_pd_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_pd_mask_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_pd_mask::<31>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_pd_mask::<31>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_pd_mask::<31>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_pd_mask_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_pd_mask_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_pd_mask_imm_15_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_pd_mask::<15>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_pd_mask::<15>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_pd_mask::<15>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_pd_mask_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_pd_mask_imm_15_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_pd_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m128d_from([1.0, 2.0]);
        let b = create__m128d_from([3.0, 4.0]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm_mask_cmp_pd_mask::<0>(k1, a, b);
        let plain = _mm_cmp_pd_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(e, "_mm_mask_cmp_pd_mask::<0>(k1, a, b) vs _mm_cmp_pd_mask::<0>(a, b)")
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_pd_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_pd_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_pd_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_pd_mask::<0, 8>(
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_pd_mask::<0, 8>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_pd_mask::<0, 8>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_pd_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_pd_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_pd_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_pd_mask::<0, 8>(
            create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]),
            create__m512d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64, 14.0f64, 5.0f64, 16.0f64, 3.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_pd_mask::<0, 8>(create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]), create__m512d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64, 14.0f64, 5.0f64, 16.0f64, 3.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_pd_mask::<0, 8>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_pd_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_pd_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_pd_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_pd_mask::<0, 8>(
            create__m512d_from([
                100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
            ]),
            create__m512d_from([
                110.0f64, 210.0f64, 310.0f64, 410.0f64, 510.0f64, 610.0f64, 710.0f64, 810.0f64,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_pd_mask::<0, 8>(create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]), create__m512d_from([110.0f64, 210.0f64, 310.0f64, 410.0f64, 510.0f64, 610.0f64, 710.0f64, 810.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_pd_mask::<0, 8>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_pd_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_pd_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_pd_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_pd_mask::<0, 8>(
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
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_pd_mask::<0, 8>(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_pd_mask::<0, 8>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_pd_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_pd_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_pd_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_pd_mask::<0, 8>(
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
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_pd_mask::<0, 8>(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_pd_mask::<0, 8>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_pd_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_pd_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_pd_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_pd_mask::<0, 8>(
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_pd_mask::<0, 8>(create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_pd_mask::<0, 8>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_pd_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_pd_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_pd_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_pd_mask::<0, 8>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_pd_mask::<0, 8>(create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]), create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_pd_mask::<0, 8>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_pd_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_pd_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_pd_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_pd_mask::<0, 8>(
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
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_pd_mask::<0, 8>(create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]), create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_pd_mask::<0, 8>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_pd_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_pd_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_pd_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_pd_mask::<0, 8>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_pd_mask::<0, 8>(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_pd_mask::<0, 8>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_pd_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_pd_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_round_pd_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_cmp_round_pd_mask::<0, 8>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_round_pd_mask::<0, 8>(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_round_pd_mask::<0, 8>(create_random__m512d(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_round_pd_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_round_pd_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_pd_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_pd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_pd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m512d(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_pd_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_pd_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]),
            create__m512d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64, 14.0f64, 5.0f64, 16.0f64, 3.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_pd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]), create__m512d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64, 14.0f64, 5.0f64, 16.0f64, 3.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_pd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m512d(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_pd_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_pd_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m512d_from([
                100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
            ]),
            create__m512d_from([
                110.0f64, 210.0f64, 310.0f64, 410.0f64, 510.0f64, 610.0f64, 710.0f64, 810.0f64,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_pd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]), create__m512d_from([110.0f64, 210.0f64, 310.0f64, 410.0f64, 510.0f64, 610.0f64, 710.0f64, 810.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_pd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m512d(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_pd_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_pd_mask::<0, 8>(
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
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_pd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_pd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m512d(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_pd_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_pd_mask::<0, 8>(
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
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_pd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_pd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m512d(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_pd_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_pd_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_pd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_pd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m512d(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_pd_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_pd_mask::<0, 8>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_pd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]), create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_pd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m512d(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_pd_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_pd_mask::<0, 8>(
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
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_pd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]), create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_pd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m512d(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_pd_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_pd_mask::<0, 8>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_pd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_pd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m512d(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_pd_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm512_mask_cmp_round_pd_mask::<0, 8>(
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
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_round_pd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_round_pd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m512d(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_pd_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let b = create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm512_mask_cmp_round_pd_mask::<0, 8>(k1, a, b);
        let plain = _mm512_cmp_round_pd_mask::<0, 8>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_cmp_round_pd_mask::<0, 8>(k1, a, b) vs _mm512_cmp_round_pd_mask::<0, 8>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_round_pd_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_round_pd_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ss_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_ss_mask::<0>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ss_mask::<0>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ss_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ss_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ss_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ss_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_ss_mask::<0>(
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ss_mask::<0>(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ss_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ss_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ss_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ss_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_ss_mask::<0>(
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ss_mask::<0>(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ss_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ss_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ss_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ss_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_ss_mask::<0>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ss_mask::<0>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ss_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ss_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ss_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ss_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_ss_mask::<0>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ss_mask::<0>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ss_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ss_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ss_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ss_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_ss_mask::<0>(
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ss_mask::<0>(create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ss_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ss_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ss_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ss_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_ss_mask::<0>(
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ss_mask::<0>(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ss_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ss_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ss_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ss_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_ss_mask::<0>(
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ss_mask::<0>(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ss_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ss_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ss_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ss_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_ss_mask::<0>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ss_mask::<0>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ss_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ss_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ss_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ss_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_ss_mask::<0>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ss_mask::<0>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ss_mask::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ss_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ss_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ss_mask_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_ss_mask::<1>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ss_mask::<1>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ss_mask::<1>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ss_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ss_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ss_mask_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_ss_mask::<31>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ss_mask::<31>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ss_mask::<31>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ss_mask_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ss_mask_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_ss_mask_imm_15_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_ss_mask::<15>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_ss_mask::<15>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_ss_mask::<15>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_ss_mask_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_ss_mask_imm_15_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ss_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_ss_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ss_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ss_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ss_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ss_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ss_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_ss_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ss_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ss_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ss_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ss_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ss_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_ss_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ss_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ss_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ss_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ss_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ss_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_ss_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ss_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ss_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ss_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ss_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ss_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_ss_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ss_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ss_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ss_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ss_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ss_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_ss_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ss_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ss_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ss_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ss_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ss_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_ss_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ss_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ss_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ss_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ss_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ss_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_ss_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ss_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ss_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ss_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ss_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ss_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_ss_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ss_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ss_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ss_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ss_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ss_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_ss_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ss_mask::<0>(create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ss_mask::<0>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ss_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ss_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ss_mask_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_ss_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ss_mask::<1>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ss_mask::<1>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ss_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ss_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ss_mask_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_ss_mask::<31>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ss_mask::<31>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ss_mask::<31>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ss_mask_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ss_mask_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ss_mask_imm_15_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_ss_mask::<15>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_ss_mask::<15>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_ss_mask::<15>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ss_mask_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ss_mask_imm_15_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_ss_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m128_from([1.0, 2.0, 3.0, 4.0]);
        let b = create__m128_from([5.0, 6.0, 7.0, 8.0]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm_mask_cmp_ss_mask::<0>(k1, a, b);
        let plain = _mm_cmp_ss_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(e, "_mm_mask_cmp_ss_mask::<0>(k1, a, b) vs _mm_cmp_ss_mask::<0>(a, b)")
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_ss_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_ss_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_ss_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_ss_mask::<0, 8>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_ss_mask::<0, 8>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_ss_mask::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_ss_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_ss_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_ss_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_ss_mask::<0, 8>(
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_ss_mask::<0, 8>(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_ss_mask::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_ss_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_ss_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_ss_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_ss_mask::<0, 8>(
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_ss_mask::<0, 8>(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_ss_mask::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_ss_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_ss_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_ss_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_ss_mask::<0, 8>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_ss_mask::<0, 8>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_ss_mask::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_ss_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_ss_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_ss_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_ss_mask::<0, 8>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_ss_mask::<0, 8>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_ss_mask::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_ss_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_ss_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_ss_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_ss_mask::<0, 8>(
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_ss_mask::<0, 8>(create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_ss_mask::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_ss_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_ss_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_ss_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_ss_mask::<0, 8>(
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_ss_mask::<0, 8>(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_ss_mask::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_ss_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_ss_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_ss_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_ss_mask::<0, 8>(
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_ss_mask::<0, 8>(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_ss_mask::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_ss_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_ss_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_ss_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_ss_mask::<0, 8>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_ss_mask::<0, 8>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_ss_mask::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_ss_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_ss_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_ss_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_ss_mask::<0, 8>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_ss_mask::<0, 8>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_ss_mask::<0, 8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_ss_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_ss_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_ss_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_ss_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_ss_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_ss_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_ss_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_ss_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_ss_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_ss_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_ss_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_ss_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_ss_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_ss_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_ss_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_ss_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_ss_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_ss_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_ss_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_ss_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_ss_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_ss_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_ss_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_ss_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_ss_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_ss_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_ss_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_ss_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_ss_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_ss_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_ss_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_ss_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_ss_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_ss_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_ss_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_ss_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_ss_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_ss_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_ss_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_ss_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_ss_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_ss_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_ss_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m128_from([1.0, 2.0, 3.0, 4.0]);
        let b = create__m128_from([5.0, 6.0, 7.0, 8.0]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm_mask_cmp_round_ss_mask::<0, 8>(k1, a, b);
        let plain = _mm_cmp_round_ss_mask::<0, 8>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_mask_cmp_round_ss_mask::<0, 8>(k1, a, b) vs _mm_cmp_round_ss_mask::<0, 8>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_ss_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_ss_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_sd_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_sd_mask::<0>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]));
        check_int_equality(result, 0).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cmp_sd_mask::<0>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_sd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_sd_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_sd_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_sd_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_sd_mask::<0>(
            create__m128d_from([0.0f64, -1.0f64]),
            create__m128d_from([10.0f64, 9.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cmp_sd_mask::<0>(create__m128d_from([0.0f64, -1.0f64]), create__m128d_from([10.0f64, 9.0f64]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_sd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_sd_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_sd_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_sd_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_sd_mask::<0>(
            create__m128d_from([100.0f64, 200.0f64]),
            create__m128d_from([110.0f64, 210.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_sd_mask::<0>(create__m128d_from([100.0f64, 200.0f64]), create__m128d_from([110.0f64, 210.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_sd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_sd_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_sd_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_sd_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_sd_mask::<0>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_sd_mask::<0>(create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_sd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_sd_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_sd_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_sd_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_sd_mask::<0>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_sd_mask::<0>(create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_sd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_sd_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_sd_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_sd_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_sd_mask::<0>(create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]));
        check_int_equality(result, 1).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cmp_sd_mask::<0>(create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_sd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_sd_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_sd_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_sd_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_sd_mask::<0>(
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_sd_mask::<0>(create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_sd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_sd_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_sd_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_sd_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_sd_mask::<0>(
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_sd_mask::<0>(create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_sd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_sd_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_sd_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_sd_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_sd_mask::<0>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MAX, f64::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_sd_mask::<0>(create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_sd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_sd_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_sd_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_sd_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_sd_mask::<0>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MIN, f64::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_sd_mask::<0>(create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_sd_mask::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_sd_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_sd_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_sd_mask_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_sd_mask::<1>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]));
        check_int_equality(result, 1).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cmp_sd_mask::<1>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_sd_mask::<1>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_sd_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_sd_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_sd_mask_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_sd_mask::<31>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]));
        check_int_equality(result, 1).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cmp_sd_mask::<31>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_sd_mask::<31>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_sd_mask_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_sd_mask_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_sd_mask_imm_15_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_sd_mask::<15>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]));
        check_int_equality(result, 1).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cmp_sd_mask::<15>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_sd_mask::<15>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_sd_mask_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_sd_mask_imm_15_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_sd_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_sd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_sd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_sd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_sd_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_sd_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_sd_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_sd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0f64, -1.0f64]),
            create__m128d_from([10.0f64, 9.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_sd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([0.0f64, -1.0f64]), create__m128d_from([10.0f64, 9.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_sd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_sd_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_sd_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_sd_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_sd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([100.0f64, 200.0f64]),
            create__m128d_from([110.0f64, 210.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_sd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([100.0f64, 200.0f64]), create__m128d_from([110.0f64, 210.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_sd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_sd_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_sd_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_sd_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_sd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_sd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_sd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_sd_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_sd_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_sd_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_sd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_sd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_sd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_sd_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_sd_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_sd_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_sd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0, 0.0]),
            create__m128d_from([0.0, 0.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_sd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_sd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_sd_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_sd_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_sd_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_sd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_sd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_sd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_sd_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_sd_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_sd_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_sd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_sd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_sd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_sd_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_sd_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_sd_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_sd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MAX, f64::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_sd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_sd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_sd_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_sd_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_sd_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_sd_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MIN, f64::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_sd_mask::<0>(create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_sd_mask::<0>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_sd_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_sd_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_sd_mask_imm_1_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_sd_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_sd_mask::<1>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_sd_mask::<1>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_sd_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_sd_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_sd_mask_imm_31_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_sd_mask::<31>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_sd_mask::<31>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_sd_mask::<31>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_sd_mask_imm_31() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_sd_mask_imm_31_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_sd_mask_imm_15_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_sd_mask::<15>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_sd_mask::<15>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_sd_mask::<15>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_sd_mask_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_sd_mask_imm_15_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_sd_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m128d_from([1.0, 2.0]);
        let b = create__m128d_from([3.0, 4.0]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm_mask_cmp_sd_mask::<0>(k1, a, b);
        let plain = _mm_cmp_sd_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(e, "_mm_mask_cmp_sd_mask::<0>(k1, a, b) vs _mm_cmp_sd_mask::<0>(a, b)")
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_sd_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_sd_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_sd_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_sd_mask::<0, 8>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]));
        check_int_equality(result, 0).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cmp_round_sd_mask::<0, 8>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_sd_mask::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_sd_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_sd_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_sd_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_sd_mask::<0, 8>(
            create__m128d_from([0.0f64, -1.0f64]),
            create__m128d_from([10.0f64, 9.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_sd_mask::<0, 8>(create__m128d_from([0.0f64, -1.0f64]), create__m128d_from([10.0f64, 9.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_sd_mask::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_sd_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_sd_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_sd_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_sd_mask::<0, 8>(
            create__m128d_from([100.0f64, 200.0f64]),
            create__m128d_from([110.0f64, 210.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_sd_mask::<0, 8>(create__m128d_from([100.0f64, 200.0f64]), create__m128d_from([110.0f64, 210.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_sd_mask::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_sd_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_sd_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_sd_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_sd_mask::<0, 8>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_sd_mask::<0, 8>(create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_sd_mask::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_sd_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_sd_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_sd_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_sd_mask::<0, 8>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_sd_mask::<0, 8>(create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_sd_mask::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_sd_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_sd_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_sd_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_sd_mask::<0, 8>(create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]));
        check_int_equality(result, 1).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cmp_round_sd_mask::<0, 8>(create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_sd_mask::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_sd_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_sd_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_sd_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_sd_mask::<0, 8>(
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_sd_mask::<0, 8>(create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_sd_mask::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_sd_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_sd_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_sd_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_sd_mask::<0, 8>(
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_sd_mask::<0, 8>(create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_sd_mask::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_sd_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_sd_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_sd_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_sd_mask::<0, 8>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MAX, f64::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_sd_mask::<0, 8>(create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_sd_mask::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_sd_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_sd_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_round_sd_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_cmp_round_sd_mask::<0, 8>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MIN, f64::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_round_sd_mask::<0, 8>(create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_round_sd_mask::<0, 8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_round_sd_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_round_sd_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_sd_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_sd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_sd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_sd_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_sd_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_sd_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0f64, -1.0f64]),
            create__m128d_from([10.0f64, 9.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_sd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([0.0f64, -1.0f64]), create__m128d_from([10.0f64, 9.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_sd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_sd_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_sd_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([100.0f64, 200.0f64]),
            create__m128d_from([110.0f64, 210.0f64]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_sd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([100.0f64, 200.0f64]), create__m128d_from([110.0f64, 210.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_sd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_sd_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_sd_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_sd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_sd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_sd_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_sd_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_sd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_sd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_sd_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_sd_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0, 0.0]),
            create__m128d_from([0.0, 0.0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_sd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_sd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_sd_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_sd_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_sd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_sd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_sd_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_sd_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_sd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_sd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_sd_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_sd_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MAX, f64::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_sd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_sd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_sd_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = _mm_mask_cmp_round_sd_mask::<0, 8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MIN, f64::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_round_sd_mask::<0, 8>(create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cmp_round_sd_mask::<0, 8>(
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_sd_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m128d_from([1.0, 2.0]);
        let b = create__m128d_from([3.0, 4.0]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm_mask_cmp_round_sd_mask::<0, 8>(k1, a, b);
        let plain = _mm_cmp_round_sd_mask::<0, 8>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_mask_cmp_round_sd_mask::<0, 8>(k1, a, b) vs _mm_cmp_round_sd_mask::<0, 8>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_round_sd_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_round_sd_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu32_mask_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu32_mask::<0>(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu32_mask::<0>(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu32_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu32_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu32_mask_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu32_mask::<0>(
            create__m512i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
            create__m512i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu32_mask::<0>(create__m512i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]), create__m512i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu32_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu32_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu32_mask_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu32_mask::<0>(
            create__m512i_from_i32_array([
                100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600,
            ]),
            create__m512i_from_i32_array([
                110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu32_mask::<0>(create__m512i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600]), create__m512i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu32_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu32_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu32_mask_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu32_mask::<0>(
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu32_mask::<0>(create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu32_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu32_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu32_mask_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu32_mask::<0>(
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu32_mask::<0>(create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu32_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu32_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu32_mask_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu32_mask::<0>(
            create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu32_mask::<0>(create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu32_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu32_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu32_mask_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu32_mask::<0>(
            create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
            create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu32_mask::<0>(create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]), create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu32_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu32_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu32_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu32_mask::<0>(
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
            ]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu32_mask::<0>(create__m512i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]), create__m512i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu32_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu32_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu32_mask_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu32_mask::<0>(
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu32_mask::<0>(create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu32_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu32_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu32_mask_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu32_mask::<0>(
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu32_mask::<0>(create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu32_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu32_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu32_mask_imm_1_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu32_mask::<1>(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu32_mask::<1>(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu32_mask::<1>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu32_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu32_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu32_mask_imm_7_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu32_mask::<7>(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu32_mask::<7>(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu32_mask::<7>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu32_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu32_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu32_mask_imm_3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu32_mask::<3>(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu32_mask::<3>(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu32_mask::<3>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu32_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu32_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu32_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu32_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
            create__m512i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]), create__m512i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu32_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([
                100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600,
            ]),
            create__m512i_from_i32_array([
                110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600]), create__m512i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu32_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu32_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu32_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu32_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
            create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]), create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu32_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
            ]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]), create__m512i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu32_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu32_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu32_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_imm_1_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu32_mask::<1>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu32_mask::<1>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu32_mask::<1>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu32_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_imm_7_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu32_mask::<7>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu32_mask::<7>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu32_mask::<7>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu32_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_imm_3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu32_mask::<3>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu32_mask::<3>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu32_mask::<3>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu32_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
        let b = create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
        let k1 = create__mmask16_from(0b0101010101010101);
        let masked = _mm512_mask_cmp_epu32_mask::<0>(k1, a, b);
        let plain = _mm512_cmp_epu32_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_cmp_epu32_mask::<0>(k1, a, b) vs _mm512_cmp_epu32_mask::<0>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu32_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu32_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu32_mask_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu32_mask::<0>(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu32_mask::<0>(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu32_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu32_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu32_mask_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu32_mask::<0>(
            create__m256i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7]),
            create__m256i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu32_mask::<0>(create__m256i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7]), create__m256i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu32_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu32_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu32_mask_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu32_mask::<0>(
            create__m256i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800]),
            create__m256i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu32_mask::<0>(create__m256i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800]), create__m256i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu32_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu32_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu32_mask_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu32_mask::<0>(
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu32_mask::<0>(create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu32_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu32_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu32_mask_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu32_mask::<0>(
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu32_mask::<0>(create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu32_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu32_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu32_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu32_mask::<0>(
            create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]),
            create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu32_mask::<0>(create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]), create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu32_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu32_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu32_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu32_mask::<0>(
            create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]),
            create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu32_mask::<0>(create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]), create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu32_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu32_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu32_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu32_mask::<0>(
            create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]),
            create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu32_mask::<0>(create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]), create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu32_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu32_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu32_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu32_mask::<0>(
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu32_mask::<0>(create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu32_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu32_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu32_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu32_mask::<0>(
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu32_mask::<0>(create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu32_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu32_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu32_mask_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu32_mask::<1>(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu32_mask::<1>(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu32_mask::<1>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu32_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu32_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu32_mask_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu32_mask::<7>(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu32_mask::<7>(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu32_mask::<7>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu32_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu32_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu32_mask_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu32_mask::<3>(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu32_mask::<3>(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu32_mask::<3>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu32_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu32_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu32_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu32_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7]),
            create__m256i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7]), create__m256i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu32_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800]),
            create__m256i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800]), create__m256i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu32_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu32_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu32_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]),
            create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]), create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu32_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]),
            create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]), create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu32_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]),
            create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]), create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu32_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu32_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu32_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu32_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu32_mask::<1>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu32_mask::<1>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu32_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu32_mask::<7>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu32_mask::<7>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu32_mask::<7>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu32_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu32_mask::<3>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu32_mask::<3>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu32_mask::<3>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu32_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]);
        let b = create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm256_mask_cmp_epu32_mask::<0>(k1, a, b);
        let plain = _mm256_cmp_epu32_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_mask_cmp_epu32_mask::<0>(k1, a, b) vs _mm256_cmp_epu32_mask::<0>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu32_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu32_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu32_mask_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu32_mask::<0>(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu32_mask::<0>(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu32_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu32_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu32_mask_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu32_mask::<0>(
            create__m128i_from_i32_array([0, -1, 2, -3]),
            create__m128i_from_i32_array([10, 9, 12, 7]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu32_mask::<0>(create__m128i_from_i32_array([0, -1, 2, -3]), create__m128i_from_i32_array([10, 9, 12, 7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu32_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu32_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu32_mask_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu32_mask::<0>(
            create__m128i_from_i32_array([100, 200, 300, 400]),
            create__m128i_from_i32_array([110, 210, 310, 410]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu32_mask::<0>(create__m128i_from_i32_array([100, 200, 300, 400]), create__m128i_from_i32_array([110, 210, 310, 410]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu32_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu32_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu32_mask_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu32_mask::<0>(
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu32_mask::<0>(create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu32_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu32_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu32_mask_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu32_mask::<0>(
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu32_mask::<0>(create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu32_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu32_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu32_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu32_mask::<0>(
            create__m128i_from_i32_array([0, 0, 0, 0]),
            create__m128i_from_i32_array([0, 0, 0, 0]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu32_mask::<0>(create__m128i_from_i32_array([0, 0, 0, 0]), create__m128i_from_i32_array([0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu32_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu32_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu32_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu32_mask::<0>(
            create__m128i_from_i32_array([-1, -1, -1, -1]),
            create__m128i_from_i32_array([-1, -1, -1, -1]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu32_mask::<0>(create__m128i_from_i32_array([-1, -1, -1, -1]), create__m128i_from_i32_array([-1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu32_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu32_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu32_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu32_mask::<0>(
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu32_mask::<0>(create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]), create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu32_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu32_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu32_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu32_mask::<0>(
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu32_mask::<0>(create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu32_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu32_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu32_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu32_mask::<0>(
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu32_mask::<0>(create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu32_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu32_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu32_mask_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu32_mask::<1>(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu32_mask::<1>(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu32_mask::<1>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu32_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu32_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu32_mask_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu32_mask::<7>(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu32_mask::<7>(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu32_mask::<7>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu32_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu32_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu32_mask_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu32_mask::<3>(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu32_mask::<3>(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu32_mask::<3>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu32_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu32_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu32_mask_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu32_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu32_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu32_mask_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([0, -1, 2, -3]),
            create__m128i_from_i32_array([10, 9, 12, 7]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([0, -1, 2, -3]), create__m128i_from_i32_array([10, 9, 12, 7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu32_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu32_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu32_mask_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([100, 200, 300, 400]),
            create__m128i_from_i32_array([110, 210, 310, 410]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([100, 200, 300, 400]), create__m128i_from_i32_array([110, 210, 310, 410]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu32_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu32_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu32_mask_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu32_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu32_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu32_mask_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu32_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu32_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu32_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([0, 0, 0, 0]),
            create__m128i_from_i32_array([0, 0, 0, 0]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([0, 0, 0, 0]), create__m128i_from_i32_array([0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu32_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu32_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu32_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([-1, -1, -1, -1]),
            create__m128i_from_i32_array([-1, -1, -1, -1]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([-1, -1, -1, -1]), create__m128i_from_i32_array([-1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu32_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu32_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu32_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]), create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu32_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu32_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu32_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu32_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu32_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu32_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu32_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu32_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu32_mask_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu32_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu32_mask::<1>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu32_mask::<1>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu32_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu32_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu32_mask_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu32_mask::<7>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu32_mask::<7>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu32_mask::<7>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu32_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu32_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu32_mask_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu32_mask::<3>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu32_mask::<3>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu32_mask::<3>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu32_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu32_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu32_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m128i_from_i32_array([1, 2, 3, 4]);
        let b = create__m128i_from_i32_array([5, 6, 7, 8]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm_mask_cmp_epu32_mask::<0>(k1, a, b);
        let plain = _mm_cmp_epu32_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_mask_cmp_epu32_mask::<0>(k1, a, b) vs _mm_cmp_epu32_mask::<0>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu32_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu32_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi32_mask_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi32_mask::<0>(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi32_mask::<0>(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi32_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi32_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi32_mask_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi32_mask::<0>(
            create__m512i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
            create__m512i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi32_mask::<0>(create__m512i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]), create__m512i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi32_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi32_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi32_mask_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi32_mask::<0>(
            create__m512i_from_i32_array([
                100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600,
            ]),
            create__m512i_from_i32_array([
                110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi32_mask::<0>(create__m512i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600]), create__m512i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi32_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi32_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi32_mask_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi32_mask::<0>(
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi32_mask::<0>(create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi32_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi32_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi32_mask_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi32_mask::<0>(
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi32_mask::<0>(create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi32_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi32_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi32_mask_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi32_mask::<0>(
            create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi32_mask::<0>(create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi32_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi32_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi32_mask_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi32_mask::<0>(
            create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
            create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi32_mask::<0>(create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]), create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi32_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi32_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi32_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi32_mask::<0>(
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
            ]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi32_mask::<0>(create__m512i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]), create__m512i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi32_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi32_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi32_mask_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi32_mask::<0>(
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi32_mask::<0>(create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi32_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi32_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi32_mask_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi32_mask::<0>(
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi32_mask::<0>(create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi32_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi32_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi32_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi32_mask_imm_1_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi32_mask::<1>(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi32_mask::<1>(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi32_mask::<1>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi32_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi32_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi32_mask_imm_7_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi32_mask::<7>(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 65535).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi32_mask::<7>(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi32_mask::<7>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi32_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi32_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi32_mask_imm_3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi32_mask::<3>(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi32_mask::<3>(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi32_mask::<3>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi32_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi32_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi32_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi32_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
            create__m512i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]), create__m512i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi32_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([
                100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600,
            ]),
            create__m512i_from_i32_array([
                110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600]), create__m512i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi32_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi32_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi32_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi32_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
            create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]), create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi32_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
            ]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]), create__m512i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi32_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi32_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi32_mask::<0>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi32_mask::<0>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi32_mask::<0>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi32_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_imm_1_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi32_mask::<1>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi32_mask::<1>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi32_mask::<1>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi32_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_imm_7_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi32_mask::<7>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 21845).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi32_mask::<7>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi32_mask::<7>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi32_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_imm_3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi32_mask::<3>(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi32_mask::<3>(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi32_mask::<3>(
                create_random__mmask16(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi32_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
        let b = create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
        let k1 = create__mmask16_from(0b0101010101010101);
        let masked = _mm512_mask_cmp_epi32_mask::<0>(k1, a, b);
        let plain = _mm512_cmp_epi32_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_cmp_epi32_mask::<0>(k1, a, b) vs _mm512_cmp_epi32_mask::<0>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi32_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi32_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi32_mask_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi32_mask::<0>(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi32_mask::<0>(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi32_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi32_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi32_mask_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi32_mask::<0>(
            create__m256i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7]),
            create__m256i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi32_mask::<0>(create__m256i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7]), create__m256i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi32_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi32_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi32_mask_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi32_mask::<0>(
            create__m256i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800]),
            create__m256i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi32_mask::<0>(create__m256i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800]), create__m256i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi32_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi32_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi32_mask_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi32_mask::<0>(
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi32_mask::<0>(create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi32_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi32_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi32_mask_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi32_mask::<0>(
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi32_mask::<0>(create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi32_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi32_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi32_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi32_mask::<0>(
            create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]),
            create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi32_mask::<0>(create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]), create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi32_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi32_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi32_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi32_mask::<0>(
            create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]),
            create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi32_mask::<0>(create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]), create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi32_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi32_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi32_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi32_mask::<0>(
            create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]),
            create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi32_mask::<0>(create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]), create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi32_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi32_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi32_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi32_mask::<0>(
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi32_mask::<0>(create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi32_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi32_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi32_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi32_mask::<0>(
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi32_mask::<0>(create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi32_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi32_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi32_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi32_mask_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi32_mask::<1>(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi32_mask::<1>(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi32_mask::<1>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi32_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi32_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi32_mask_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi32_mask::<7>(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi32_mask::<7>(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi32_mask::<7>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi32_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi32_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi32_mask_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi32_mask::<3>(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi32_mask::<3>(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi32_mask::<3>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi32_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi32_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi32_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi32_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7]),
            create__m256i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7]), create__m256i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi32_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800]),
            create__m256i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800]), create__m256i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi32_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi32_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi32_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]),
            create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]), create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi32_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]),
            create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]), create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi32_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]),
            create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]), create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi32_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi32_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi32_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi32_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi32_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi32_mask::<1>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi32_mask::<1>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi32_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi32_mask::<7>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi32_mask::<7>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi32_mask::<7>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi32_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi32_mask::<3>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi32_mask::<3>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi32_mask::<3>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi32_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]);
        let b = create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm256_mask_cmp_epi32_mask::<0>(k1, a, b);
        let plain = _mm256_cmp_epi32_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_mask_cmp_epi32_mask::<0>(k1, a, b) vs _mm256_cmp_epi32_mask::<0>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi32_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi32_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi32_mask_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi32_mask::<0>(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi32_mask::<0>(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi32_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi32_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi32_mask_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi32_mask::<0>(
            create__m128i_from_i32_array([0, -1, 2, -3]),
            create__m128i_from_i32_array([10, 9, 12, 7]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi32_mask::<0>(create__m128i_from_i32_array([0, -1, 2, -3]), create__m128i_from_i32_array([10, 9, 12, 7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi32_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi32_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi32_mask_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi32_mask::<0>(
            create__m128i_from_i32_array([100, 200, 300, 400]),
            create__m128i_from_i32_array([110, 210, 310, 410]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi32_mask::<0>(create__m128i_from_i32_array([100, 200, 300, 400]), create__m128i_from_i32_array([110, 210, 310, 410]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi32_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi32_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi32_mask_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi32_mask::<0>(
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi32_mask::<0>(create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi32_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi32_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi32_mask_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi32_mask::<0>(
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi32_mask::<0>(create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi32_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi32_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi32_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi32_mask::<0>(
            create__m128i_from_i32_array([0, 0, 0, 0]),
            create__m128i_from_i32_array([0, 0, 0, 0]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi32_mask::<0>(create__m128i_from_i32_array([0, 0, 0, 0]), create__m128i_from_i32_array([0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi32_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi32_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi32_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi32_mask::<0>(
            create__m128i_from_i32_array([-1, -1, -1, -1]),
            create__m128i_from_i32_array([-1, -1, -1, -1]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi32_mask::<0>(create__m128i_from_i32_array([-1, -1, -1, -1]), create__m128i_from_i32_array([-1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi32_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi32_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi32_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi32_mask::<0>(
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi32_mask::<0>(create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]), create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi32_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi32_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi32_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi32_mask::<0>(
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi32_mask::<0>(create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi32_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi32_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi32_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi32_mask::<0>(
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi32_mask::<0>(create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi32_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi32_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi32_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi32_mask_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi32_mask::<1>(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi32_mask::<1>(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi32_mask::<1>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi32_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi32_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi32_mask_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi32_mask::<7>(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi32_mask::<7>(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi32_mask::<7>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi32_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi32_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi32_mask_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi32_mask::<3>(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi32_mask::<3>(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi32_mask::<3>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi32_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi32_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi32_mask_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi32_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi32_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi32_mask_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([0, -1, 2, -3]),
            create__m128i_from_i32_array([10, 9, 12, 7]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([0, -1, 2, -3]), create__m128i_from_i32_array([10, 9, 12, 7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi32_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi32_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi32_mask_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([100, 200, 300, 400]),
            create__m128i_from_i32_array([110, 210, 310, 410]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([100, 200, 300, 400]), create__m128i_from_i32_array([110, 210, 310, 410]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi32_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi32_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi32_mask_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi32_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi32_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi32_mask_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi32_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi32_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi32_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([0, 0, 0, 0]),
            create__m128i_from_i32_array([0, 0, 0, 0]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([0, 0, 0, 0]), create__m128i_from_i32_array([0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi32_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi32_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi32_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([-1, -1, -1, -1]),
            create__m128i_from_i32_array([-1, -1, -1, -1]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([-1, -1, -1, -1]), create__m128i_from_i32_array([-1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi32_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi32_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi32_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]), create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi32_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi32_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi32_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi32_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi32_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi32_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi32_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi32_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi32_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi32_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi32_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi32_mask_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi32_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi32_mask::<1>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi32_mask::<1>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi32_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi32_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi32_mask_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi32_mask::<7>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi32_mask::<7>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi32_mask::<7>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi32_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi32_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi32_mask_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi32_mask::<3>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi32_mask::<3>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi32_mask::<3>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi32_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi32_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi32_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m128i_from_i32_array([1, 2, 3, 4]);
        let b = create__m128i_from_i32_array([5, 6, 7, 8]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm_mask_cmp_epi32_mask::<0>(k1, a, b);
        let plain = _mm_cmp_epi32_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_mask_cmp_epi32_mask::<0>(k1, a, b) vs _mm_cmp_epi32_mask::<0>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi32_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi32_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu64_mask_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu64_mask::<0>(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu64_mask::<0>(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu64_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu64_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu64_mask_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu64_mask::<0>(
            create__m512i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
            create__m512i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu64_mask::<0>(create__m512i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]), create__m512i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu64_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu64_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu64_mask_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu64_mask::<0>(
            create__m512i_from_i32_array([
                100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600,
            ]),
            create__m512i_from_i32_array([
                110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu64_mask::<0>(create__m512i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600]), create__m512i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu64_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu64_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu64_mask_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu64_mask::<0>(
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu64_mask::<0>(create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu64_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu64_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu64_mask_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu64_mask::<0>(
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu64_mask::<0>(create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu64_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu64_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu64_mask_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu64_mask::<0>(
            create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu64_mask::<0>(create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu64_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu64_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu64_mask_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu64_mask::<0>(
            create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
            create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu64_mask::<0>(create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]), create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu64_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu64_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu64_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu64_mask::<0>(
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
            ]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu64_mask::<0>(create__m512i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]), create__m512i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu64_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu64_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu64_mask_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu64_mask::<0>(
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu64_mask::<0>(create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu64_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu64_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu64_mask_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu64_mask::<0>(
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu64_mask::<0>(create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu64_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu64_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu64_mask_imm_1_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu64_mask::<1>(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu64_mask::<1>(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu64_mask::<1>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu64_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu64_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu64_mask_imm_7_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu64_mask::<7>(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu64_mask::<7>(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu64_mask::<7>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu64_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu64_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epu64_mask_imm_3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epu64_mask::<3>(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epu64_mask::<3>(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epu64_mask::<3>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epu64_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epu64_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu64_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu64_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
            create__m512i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]), create__m512i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu64_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([
                100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600,
            ]),
            create__m512i_from_i32_array([
                110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600]), create__m512i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu64_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu64_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu64_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu64_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
            create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]), create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu64_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
            ]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]), create__m512i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu64_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu64_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu64_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_imm_1_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu64_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu64_mask::<1>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu64_mask::<1>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu64_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_imm_7_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu64_mask::<7>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu64_mask::<7>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu64_mask::<7>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu64_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_imm_3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epu64_mask::<3>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epu64_mask::<3>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epu64_mask::<3>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu64_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
        let b = create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm512_mask_cmp_epu64_mask::<0>(k1, a, b);
        let plain = _mm512_cmp_epu64_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_cmp_epu64_mask::<0>(k1, a, b) vs _mm512_cmp_epu64_mask::<0>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epu64_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epu64_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu64_mask_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu64_mask::<0>(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu64_mask::<0>(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu64_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu64_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu64_mask_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu64_mask::<0>(
            create__m256i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7]),
            create__m256i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu64_mask::<0>(create__m256i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7]), create__m256i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu64_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu64_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu64_mask_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu64_mask::<0>(
            create__m256i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800]),
            create__m256i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu64_mask::<0>(create__m256i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800]), create__m256i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu64_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu64_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu64_mask_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu64_mask::<0>(
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu64_mask::<0>(create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu64_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu64_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu64_mask_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu64_mask::<0>(
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu64_mask::<0>(create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu64_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu64_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu64_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu64_mask::<0>(
            create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]),
            create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu64_mask::<0>(create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]), create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu64_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu64_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu64_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu64_mask::<0>(
            create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]),
            create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu64_mask::<0>(create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]), create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu64_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu64_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu64_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu64_mask::<0>(
            create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]),
            create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu64_mask::<0>(create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]), create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu64_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu64_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu64_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu64_mask::<0>(
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu64_mask::<0>(create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu64_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu64_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu64_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu64_mask::<0>(
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu64_mask::<0>(create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu64_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu64_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu64_mask_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu64_mask::<1>(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu64_mask::<1>(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu64_mask::<1>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu64_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu64_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu64_mask_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu64_mask::<7>(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu64_mask::<7>(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu64_mask::<7>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu64_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu64_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epu64_mask_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epu64_mask::<3>(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epu64_mask::<3>(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epu64_mask::<3>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epu64_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epu64_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu64_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu64_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7]),
            create__m256i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7]), create__m256i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu64_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800]),
            create__m256i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800]), create__m256i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu64_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu64_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu64_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]),
            create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]), create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu64_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]),
            create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]), create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu64_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]),
            create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]), create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu64_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu64_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu64_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu64_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu64_mask::<1>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu64_mask::<1>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu64_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu64_mask::<7>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu64_mask::<7>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu64_mask::<7>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu64_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epu64_mask::<3>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epu64_mask::<3>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epu64_mask::<3>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu64_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]);
        let b = create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm256_mask_cmp_epu64_mask::<0>(k1, a, b);
        let plain = _mm256_cmp_epu64_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_mask_cmp_epu64_mask::<0>(k1, a, b) vs _mm256_cmp_epu64_mask::<0>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epu64_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epu64_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu64_mask_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu64_mask::<0>(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu64_mask::<0>(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu64_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu64_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu64_mask_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu64_mask::<0>(
            create__m128i_from_i32_array([0, -1, 2, -3]),
            create__m128i_from_i32_array([10, 9, 12, 7]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu64_mask::<0>(create__m128i_from_i32_array([0, -1, 2, -3]), create__m128i_from_i32_array([10, 9, 12, 7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu64_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu64_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu64_mask_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu64_mask::<0>(
            create__m128i_from_i32_array([100, 200, 300, 400]),
            create__m128i_from_i32_array([110, 210, 310, 410]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu64_mask::<0>(create__m128i_from_i32_array([100, 200, 300, 400]), create__m128i_from_i32_array([110, 210, 310, 410]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu64_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu64_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu64_mask_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu64_mask::<0>(
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu64_mask::<0>(create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu64_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu64_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu64_mask_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu64_mask::<0>(
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu64_mask::<0>(create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu64_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu64_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu64_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu64_mask::<0>(
            create__m128i_from_i32_array([0, 0, 0, 0]),
            create__m128i_from_i32_array([0, 0, 0, 0]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu64_mask::<0>(create__m128i_from_i32_array([0, 0, 0, 0]), create__m128i_from_i32_array([0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu64_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu64_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu64_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu64_mask::<0>(
            create__m128i_from_i32_array([-1, -1, -1, -1]),
            create__m128i_from_i32_array([-1, -1, -1, -1]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu64_mask::<0>(create__m128i_from_i32_array([-1, -1, -1, -1]), create__m128i_from_i32_array([-1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu64_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu64_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu64_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu64_mask::<0>(
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu64_mask::<0>(create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]), create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu64_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu64_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu64_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu64_mask::<0>(
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu64_mask::<0>(create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu64_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu64_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu64_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu64_mask::<0>(
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu64_mask::<0>(create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu64_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu64_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu64_mask_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu64_mask::<1>(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu64_mask::<1>(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu64_mask::<1>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu64_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu64_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu64_mask_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu64_mask::<7>(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu64_mask::<7>(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu64_mask::<7>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu64_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu64_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epu64_mask_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epu64_mask::<3>(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epu64_mask::<3>(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epu64_mask::<3>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epu64_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epu64_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu64_mask_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu64_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu64_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu64_mask_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([0, -1, 2, -3]),
            create__m128i_from_i32_array([10, 9, 12, 7]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([0, -1, 2, -3]), create__m128i_from_i32_array([10, 9, 12, 7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu64_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu64_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu64_mask_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([100, 200, 300, 400]),
            create__m128i_from_i32_array([110, 210, 310, 410]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([100, 200, 300, 400]), create__m128i_from_i32_array([110, 210, 310, 410]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu64_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu64_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu64_mask_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu64_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu64_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu64_mask_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu64_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu64_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu64_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([0, 0, 0, 0]),
            create__m128i_from_i32_array([0, 0, 0, 0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([0, 0, 0, 0]), create__m128i_from_i32_array([0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu64_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu64_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu64_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([-1, -1, -1, -1]),
            create__m128i_from_i32_array([-1, -1, -1, -1]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([-1, -1, -1, -1]), create__m128i_from_i32_array([-1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu64_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu64_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu64_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]), create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu64_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu64_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu64_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu64_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu64_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu64_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu64_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu64_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu64_mask_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu64_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu64_mask::<1>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu64_mask::<1>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu64_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu64_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu64_mask_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu64_mask::<7>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu64_mask::<7>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu64_mask::<7>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu64_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu64_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu64_mask_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epu64_mask::<3>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epu64_mask::<3>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epu64_mask::<3>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu64_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu64_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epu64_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m128i_from_i32_array([1, 2, 3, 4]);
        let b = create__m128i_from_i32_array([5, 6, 7, 8]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm_mask_cmp_epu64_mask::<0>(k1, a, b);
        let plain = _mm_cmp_epu64_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_mask_cmp_epu64_mask::<0>(k1, a, b) vs _mm_cmp_epu64_mask::<0>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epu64_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epu64_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi64_mask_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi64_mask::<0>(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi64_mask::<0>(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi64_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi64_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi64_mask_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi64_mask::<0>(
            create__m512i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
            create__m512i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi64_mask::<0>(create__m512i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]), create__m512i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi64_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi64_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi64_mask_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi64_mask::<0>(
            create__m512i_from_i32_array([
                100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600,
            ]),
            create__m512i_from_i32_array([
                110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi64_mask::<0>(create__m512i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600]), create__m512i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi64_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi64_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi64_mask_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi64_mask::<0>(
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi64_mask::<0>(create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi64_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi64_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi64_mask_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi64_mask::<0>(
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi64_mask::<0>(create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi64_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi64_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi64_mask_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi64_mask::<0>(
            create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi64_mask::<0>(create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi64_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi64_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi64_mask_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi64_mask::<0>(
            create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
            create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi64_mask::<0>(create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]), create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi64_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi64_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi64_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi64_mask::<0>(
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
            ]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi64_mask::<0>(create__m512i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]), create__m512i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi64_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi64_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi64_mask_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi64_mask::<0>(
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi64_mask::<0>(create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi64_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi64_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi64_mask_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi64_mask::<0>(
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi64_mask::<0>(create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi64_mask::<0>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi64_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi64_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi64_mask_imm_1_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi64_mask::<1>(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi64_mask::<1>(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi64_mask::<1>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi64_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi64_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi64_mask_imm_7_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi64_mask::<7>(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 255).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi64_mask::<7>(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi64_mask::<7>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi64_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi64_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cmp_epi64_mask_imm_3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_cmp_epi64_mask::<3>(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_cmp_epi64_mask::<3>(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cmp_epi64_mask::<3>(create_random__m512i(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cmp_epi64_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cmp_epi64_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi64_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi64_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
            create__m512i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]), create__m512i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi64_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([
                100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600,
            ]),
            create__m512i_from_i32_array([
                110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600]), create__m512i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi64_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi64_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi64_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create__m512i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi64_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
            create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]), create__m512i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi64_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
                i32::MIN,
                i32::MAX,
                0,
                -1,
            ]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]), create__m512i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi64_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi64_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m512i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m512i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi64_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_imm_1_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi64_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi64_mask::<1>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi64_mask::<1>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi64_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_imm_7_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi64_mask::<7>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 85).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi64_mask::<7>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi64_mask::<7>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi64_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_imm_3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _mm512_mask_cmp_epi64_mask::<3>(
            create__mmask8_from(0b01010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cmp_epi64_mask::<3>(create__mmask8_from(0b01010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cmp_epi64_mask::<3>(
                create_random__mmask8(),
                create_random__m512i(),
                create_random__m512i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi64_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
        let b = create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm512_mask_cmp_epi64_mask::<0>(k1, a, b);
        let plain = _mm512_cmp_epi64_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_cmp_epi64_mask::<0>(k1, a, b) vs _mm512_cmp_epi64_mask::<0>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cmp_epi64_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cmp_epi64_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi64_mask_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi64_mask::<0>(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi64_mask::<0>(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi64_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi64_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi64_mask_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi64_mask::<0>(
            create__m256i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7]),
            create__m256i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi64_mask::<0>(create__m256i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7]), create__m256i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi64_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi64_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi64_mask_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi64_mask::<0>(
            create__m256i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800]),
            create__m256i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi64_mask::<0>(create__m256i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800]), create__m256i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi64_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi64_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi64_mask_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi64_mask::<0>(
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi64_mask::<0>(create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi64_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi64_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi64_mask_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi64_mask::<0>(
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi64_mask::<0>(create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi64_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi64_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi64_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi64_mask::<0>(
            create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]),
            create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi64_mask::<0>(create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]), create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi64_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi64_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi64_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi64_mask::<0>(
            create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]),
            create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi64_mask::<0>(create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]), create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi64_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi64_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi64_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi64_mask::<0>(
            create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]),
            create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi64_mask::<0>(create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]), create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi64_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi64_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi64_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi64_mask::<0>(
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi64_mask::<0>(create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi64_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi64_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi64_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi64_mask::<0>(
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi64_mask::<0>(create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi64_mask::<0>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi64_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi64_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi64_mask_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi64_mask::<1>(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi64_mask::<1>(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi64_mask::<1>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi64_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi64_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi64_mask_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi64_mask::<7>(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 15).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi64_mask::<7>(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi64_mask::<7>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi64_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi64_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cmp_epi64_mask_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_cmp_epi64_mask::<3>(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_cmp_epi64_mask::<3>(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cmp_epi64_mask::<3>(create_random__m256i(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cmp_epi64_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cmp_epi64_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi64_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi64_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7]),
            create__m256i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([0, -1, 2, -3, 4, -5, 6, -7]), create__m256i_from_i32_array([10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi64_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800]),
            create__m256i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([100, 200, 300, 400, 500, 600, 700, 800]), create__m256i_from_i32_array([110, 210, 310, 410, 510, 610, 710, 810]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi64_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi64_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi64_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]),
            create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]), create__m256i_from_i32_array([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi64_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]),
            create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]), create__m256i_from_i32_array([-1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi64_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]),
            create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]), create__m256i_from_i32_array([i32::MIN, i32::MAX, 0, -1, i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi64_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi64_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
                i32::MAX,
            ]),
            create__m256i_from_i32_array([
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
                i32::MIN,
            ]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m256i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi64_mask::<0>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi64_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi64_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi64_mask::<1>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi64_mask::<1>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi64_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi64_mask::<7>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 5).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi64_mask::<7>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi64_mask::<7>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi64_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm256_mask_cmp_epi64_mask::<3>(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cmp_epi64_mask::<3>(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cmp_epi64_mask::<3>(
                create_random__mmask8(),
                create_random__m256i(),
                create_random__m256i(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi64_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]);
        let b = create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm256_mask_cmp_epi64_mask::<0>(k1, a, b);
        let plain = _mm256_cmp_epi64_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_mask_cmp_epi64_mask::<0>(k1, a, b) vs _mm256_cmp_epi64_mask::<0>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cmp_epi64_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cmp_epi64_mask_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi64_mask_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi64_mask::<0>(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi64_mask::<0>(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi64_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi64_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi64_mask_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi64_mask::<0>(
            create__m128i_from_i32_array([0, -1, 2, -3]),
            create__m128i_from_i32_array([10, 9, 12, 7]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi64_mask::<0>(create__m128i_from_i32_array([0, -1, 2, -3]), create__m128i_from_i32_array([10, 9, 12, 7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi64_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi64_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi64_mask_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi64_mask::<0>(
            create__m128i_from_i32_array([100, 200, 300, 400]),
            create__m128i_from_i32_array([110, 210, 310, 410]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi64_mask::<0>(create__m128i_from_i32_array([100, 200, 300, 400]), create__m128i_from_i32_array([110, 210, 310, 410]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi64_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi64_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi64_mask_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi64_mask::<0>(
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi64_mask::<0>(create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi64_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi64_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi64_mask_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi64_mask::<0>(
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi64_mask::<0>(create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi64_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi64_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi64_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi64_mask::<0>(
            create__m128i_from_i32_array([0, 0, 0, 0]),
            create__m128i_from_i32_array([0, 0, 0, 0]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi64_mask::<0>(create__m128i_from_i32_array([0, 0, 0, 0]), create__m128i_from_i32_array([0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi64_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi64_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi64_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi64_mask::<0>(
            create__m128i_from_i32_array([-1, -1, -1, -1]),
            create__m128i_from_i32_array([-1, -1, -1, -1]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi64_mask::<0>(create__m128i_from_i32_array([-1, -1, -1, -1]), create__m128i_from_i32_array([-1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi64_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi64_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi64_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi64_mask::<0>(
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi64_mask::<0>(create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]), create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi64_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi64_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi64_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi64_mask::<0>(
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi64_mask::<0>(create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi64_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi64_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi64_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi64_mask::<0>(
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi64_mask::<0>(create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi64_mask::<0>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi64_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi64_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi64_mask_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi64_mask::<1>(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi64_mask::<1>(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi64_mask::<1>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi64_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi64_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi64_mask_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi64_mask::<7>(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi64_mask::<7>(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi64_mask::<7>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi64_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi64_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cmp_epi64_mask_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_cmp_epi64_mask::<3>(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_cmp_epi64_mask::<3>(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cmp_epi64_mask::<3>(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cmp_epi64_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cmp_epi64_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi64_mask_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi64_mask() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi64_mask_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi64_mask_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([0, -1, 2, -3]),
            create__m128i_from_i32_array([10, 9, 12, 7]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([0, -1, 2, -3]), create__m128i_from_i32_array([10, 9, 12, 7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi64_mask_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi64_mask_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi64_mask_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([100, 200, 300, 400]),
            create__m128i_from_i32_array([110, 210, 310, 410]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([100, 200, 300, 400]), create__m128i_from_i32_array([110, 210, 310, 410]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi64_mask_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi64_mask_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi64_mask_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi64_mask_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi64_mask_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi64_mask_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi64_mask_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi64_mask_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi64_mask_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([0, 0, 0, 0]),
            create__m128i_from_i32_array([0, 0, 0, 0]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([0, 0, 0, 0]), create__m128i_from_i32_array([0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi64_mask_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi64_mask_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi64_mask_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([-1, -1, -1, -1]),
            create__m128i_from_i32_array([-1, -1, -1, -1]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([-1, -1, -1, -1]), create__m128i_from_i32_array([-1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi64_mask_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi64_mask_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi64_mask_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]), create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi64_mask_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi64_mask_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi64_mask_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi64_mask_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi64_mask_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi64_mask_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi64_mask::<0>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi64_mask::<0>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi64_mask::<0>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi64_mask_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi64_mask_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi64_mask_imm_1_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi64_mask::<1>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi64_mask::<1>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi64_mask::<1>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi64_mask_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi64_mask_imm_1_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi64_mask_imm_7_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi64_mask::<7>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 1).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi64_mask::<7>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi64_mask::<7>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi64_mask_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi64_mask_imm_7_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi64_mask_imm_3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = _mm_mask_cmp_epi64_mask::<3>(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        );
        check_int_equality(result, 0).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cmp_epi64_mask::<3>(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_mask_cmp_epi64_mask::<3>(create_random__mmask8(), create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi64_mask_imm_3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi64_mask_imm_3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cmp_epi64_mask_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m128i_from_i32_array([1, 2, 3, 4]);
        let b = create__m128i_from_i32_array([5, 6, 7, 8]);
        let k1 = create__mmask8_from(0b01010101);
        let masked = _mm_mask_cmp_epi64_mask::<0>(k1, a, b);
        let plain = _mm_cmp_epi64_mask::<0>(a, b);
        check_int_equality(masked, k1 & plain).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_mask_cmp_epi64_mask::<0>(k1, a, b) vs _mm_cmp_epi64_mask::<0>(a, b)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cmp_epi64_mask_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cmp_epi64_mask_vs_unmasked_impl() }
}
