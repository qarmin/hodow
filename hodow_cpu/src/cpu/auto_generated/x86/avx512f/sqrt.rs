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
fn test_x86_avx512f_mm512_sqrt_ps_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_ps(create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ])));
        check_float_array_equality(&result, &[1.0, 1.4142135, 1.7320508, 2.0, 2.236068, 2.4494898, 2.6457512, 2.828427, 3.0, 3.1622777, 3.3166249, 3.4641016, 3.6055512, 3.7416575, 3.8729835, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_ps(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_ps(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_ps_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_ps(create__m512_from([
            0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32,
            4.0f32, -5.0f32, 6.0f32, -7.0f32,
        ])));
        check_float_array_equality(&result, &[0.0, f32::NAN, 1.4142135, f32::NAN, 2.0, f32::NAN, 2.4494898, f32::NAN, 0.0, f32::NAN, 1.4142135, f32::NAN, 2.0, f32::NAN, 2.4494898, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_ps(create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_ps(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_ps_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_ps(create__m512_from([
            100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32,
            1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32,
        ])));
        check_float_array_equality(&result, &[10.0, 14.142136, 17.320509, 20.0, 22.36068, 24.494898, 26.457514, 28.284271, 30.0, 31.622776, 33.16625, 34.641018, 36.05551, 37.416573, 38.72983, 40.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_ps(create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_ps(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_ps_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_ps(create__m512_from([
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
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_ps(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_ps(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_ps_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_ps(create__m512_from([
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
        check_float_array_equality(&result, &[1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_ps(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_ps(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_ps_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_ps(create__m512_from([
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ])));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_ps(create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_ps(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_ps_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_ps(create__m512_from([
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
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_ps(create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_ps(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_ps(create__m512_from([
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
        check_float_array_equality(&result, &[f32::INFINITY, f32::NAN, -0.0, 7.666467e-20, f32::INFINITY, f32::NAN, -0.0, 7.666467e-20, f32::INFINITY, f32::NAN, -0.0, 7.666467e-20, f32::INFINITY, f32::NAN, -0.0, 7.666467e-20]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_ps(create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_ps(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f,avx")]
fn test_x86_avx512f_mm512_sqrt_ps_vs_narrow_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx")) {
        return Ok(Verdict::Skipped("avx not present"));
    }
    unsafe {
        let a_wide = create__m512_from([
            1.0f32, 2.0f32, 3.0f32, 4.0f32, 5.0f32, 6.0f32, 7.0f32, 8.0f32, 9.0f32, 10.0f32, 11.0f32, 12.0f32, 13.0f32,
            14.0f32, 15.0f32, 16.0f32,
        ]);
        let a_narrow = create__m256_from([1.0f32, 2.0f32, 3.0f32, 4.0f32, 5.0f32, 6.0f32, 7.0f32, 8.0f32]);
        let wide = unpack__m512_to_f32_array(_mm512_sqrt_ps(a_wide));
        let narrow = unpack__m256_to_f32_array(_mm256_sqrt_ps(a_narrow));
        check_float_array_equality(&wide[..8], &narrow)
            .map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_ps(a_wide) vs _mm256_sqrt_ps(a_narrow)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_ps_vs_narrow() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_ps_vs_narrow_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_ps_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_ps(
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        ));
        check_float_array_equality(&result, &[4.1231055, 2.0, 4.358899, 4.0, 4.582576, 6.0, 4.7958317, 8.0, 5.0, 10.0, 5.196152, 12.0, 5.3851647, 14.0, 5.5677643, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_ps(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__mmask16_from(0b0101010101010101), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_ps(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_ps_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_ps(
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
        check_float_array_equality(&result, &[3.1622777, -1.0, 3.4641016, -3.0, 3.7416575, -5.0, 4.0, -7.0, 3.1622777, -1.0, 3.4641016, -3.0, 3.7416575, -5.0, 4.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_ps(create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]), create__mmask16_from(0b0101010101010101), create__m512_from([10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32, 10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_ps(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_ps_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_ps(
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
        check_float_array_equality(&result, &[10.488089, 200.0, 17.606817, 400.0, 22.58318, 600.0, 26.645824, 800.0, 30.166206, 1000.0, 33.31666, 1200.0, 36.193924, 1400.0, 38.85872, 1600.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_ps(create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]), create__mmask16_from(0b0101010101010101), create__m512_from([110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32, 910.0f32, 1010.0f32, 1110.0f32, 1210.0f32, 1310.0f32, 1410.0f32, 1510.0f32, 1610.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_ps(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_ps_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_ps(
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
        check_float_array_equality(&result, &[f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_ps(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_ps(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_ps_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_ps(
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
        check_float_array_equality(&result, &[1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_ps(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_ps(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_ps_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_ps(
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_ps(create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__mmask16_from(0b0101010101010101), create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_ps(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_ps_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_ps(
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
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_ps(create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_ps(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_ps(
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
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39, f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39, f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39, f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_ps(create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_ps(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_ps_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_ps(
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
        check_float_array_equality(&result, &[1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_ps(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_ps(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_ps_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_ps_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_ps_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_ps(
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
        check_float_array_equality(&result, &[f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_ps(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_ps(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_ps_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_ps_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_ps_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ]);
        let src = create__m512_from([
            17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
        ]);
        let k = create__mmask16_from(0b0101010101010101);
        let masked = unpack__m512_to_f32_array(_mm512_mask_sqrt_ps(src, k, a));
        let plain = unpack__m512_to_f32_array(_mm512_sqrt_ps(a));
        let src_lanes = unpack__m512_to_f32_array(src);
        let expected: [f32; 16] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { src_lanes[i] });
        check_float_array_equality(&masked, &expected)
            .map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_ps(src, k, a) vs _mm512_sqrt_ps(a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_ps_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_ps_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_ps_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_ps(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 1.7320508, 0.0, 2.236068, 0.0, 2.6457512, 0.0, 3.0, 0.0, 3.3166249, 0.0, 3.6055512, 0.0, 3.8729835, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_ps(create__mmask16_from(0b0101010101010101), create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_ps(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_ps_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_ps(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32,
                4.0f32, -5.0f32, 6.0f32, -7.0f32,
            ]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 1.4142135, 0.0, 2.0, 0.0, 2.4494898, 0.0, 0.0, 0.0, 1.4142135, 0.0, 2.0, 0.0, 2.4494898, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_ps(create__mmask16_from(0b0101010101010101), create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_ps(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_ps_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_ps(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32,
                1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32,
            ]),
        ));
        check_float_array_equality(&result, &[10.0, 0.0, 17.320509, 0.0, 22.36068, 0.0, 26.457514, 0.0, 30.0, 0.0, 33.16625, 0.0, 36.05551, 0.0, 38.72983, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_ps(create__mmask16_from(0b0101010101010101), create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_ps(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_ps_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_ps(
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
        check_float_array_equality(&result, &[f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_ps(create__mmask16_from(0b0101010101010101), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_ps(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_ps_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_ps(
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
        check_float_array_equality(&result, &[1.8446743e19, 0.0, 1.8446743e19, 0.0, 1.8446743e19, 0.0, 1.8446743e19, 0.0, 1.8446743e19, 0.0, 1.8446743e19, 0.0, 1.8446743e19, 0.0, 1.8446743e19, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_ps(create__mmask16_from(0b0101010101010101), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_ps(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_ps_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_ps(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_ps(create__mmask16_from(0b0101010101010101), create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_ps(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_ps_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_ps(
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
        check_float_array_equality(&result, &[f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_ps(create__mmask16_from(0b0101010101010101), create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_ps(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_ps(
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
        check_float_array_equality(&result, &[f32::INFINITY, 0.0, -0.0, 0.0, f32::INFINITY, 0.0, -0.0, 0.0, f32::INFINITY, 0.0, -0.0, 0.0, f32::INFINITY, 0.0, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_ps(create__mmask16_from(0b0101010101010101), create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_ps(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_ps_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ]);
        let k = create__mmask16_from(0b0101010101010101);
        let masked = unpack__m512_to_f32_array(_mm512_maskz_sqrt_ps(k, a));
        let plain = unpack__m512_to_f32_array(_mm512_sqrt_ps(a));
        let expected: [f32; 16] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { 0.0 });
        check_float_array_equality(&masked, &expected)
            .map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_ps(k, a) vs _mm512_sqrt_ps(a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_ps_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_ps_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_ps_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_sqrt_ps(
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0, 3.3166249, 4.0, 3.6055512, 6.0, 3.8729835, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_ps(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_ps(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_ps_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_sqrt_ps(
            create__m256_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]),
            create__mmask8_from(0b01010101),
            create__m256_from([10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32]),
        ));
        check_float_array_equality(&result, &[3.1622777, -1.0, 3.4641016, -3.0, 3.7416575, -5.0, 4.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_ps(create__m256_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]), create__mmask8_from(0b01010101), create__m256_from([10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_ps(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_ps_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_sqrt_ps(
            create__m256_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32,
            ]),
            create__mmask8_from(0b01010101),
            create__m256_from([
                110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32,
            ]),
        ));
        check_float_array_equality(&result, &[10.488089, 200.0, 17.606817, 400.0, 22.58318, 600.0, 26.645824, 800.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_ps(create__m256_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32]), create__mmask8_from(0b01010101), create__m256_from([110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_ps(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_ps_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_sqrt_ps(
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
        check_float_array_equality(&result, &[f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_ps(create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_ps(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_ps_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_sqrt_ps(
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
        check_float_array_equality(&result, &[1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_ps(create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_ps(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_sqrt_ps(
            create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_ps(create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_ps(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_sqrt_ps(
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
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_ps(create__m256_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__mmask8_from(0b01010101), create__m256_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_ps(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_sqrt_ps(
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
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39, f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_ps(create__m256_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m256_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_ps(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_ps_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_sqrt_ps(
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
        check_float_array_equality(&result, &[1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_ps(create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_ps(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_ps_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_ps_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_ps_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_sqrt_ps(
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
        check_float_array_equality(&result, &[f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_ps(create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_ps(create_random__m256(), create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_ps_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_ps_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f,avx")]
fn test_x86_avx512f_mm256_mask_sqrt_ps_vs_unmasked_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx")) {
        return Ok(Verdict::Skipped("avx not present"));
    }
    unsafe {
        let a = create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let src = create__m256_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m256_to_f32_array(_mm256_mask_sqrt_ps(src, k, a));
        let plain = unpack__m256_to_f32_array(_mm256_sqrt_ps(a));
        let src_lanes = unpack__m256_to_f32_array(src);
        let expected: [f32; 8] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { src_lanes[i] });
        check_float_array_equality(&masked, &expected)
            .map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_ps(src, k, a) vs _mm256_sqrt_ps(a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_ps_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_ps_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_sqrt_ps_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_sqrt_ps(
            create__mmask8_from(0b01010101),
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 1.7320508, 0.0, 2.236068, 0.0, 2.6457512, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_sqrt_ps(create__mmask8_from(0b01010101), create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_sqrt_ps(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_sqrt_ps_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_sqrt_ps(
            create__mmask8_from(0b01010101),
            create__m256_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 1.4142135, 0.0, 2.0, 0.0, 2.4494898, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_sqrt_ps(create__mmask8_from(0b01010101), create__m256_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_sqrt_ps(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_sqrt_ps_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_sqrt_ps(
            create__mmask8_from(0b01010101),
            create__m256_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32,
            ]),
        ));
        check_float_array_equality(&result, &[10.0, 0.0, 17.320509, 0.0, 22.36068, 0.0, 26.457514, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_sqrt_ps(create__mmask8_from(0b01010101), create__m256_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_sqrt_ps(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_sqrt_ps_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_sqrt_ps(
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
        check_float_array_equality(&result, &[f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_sqrt_ps(create__mmask8_from(0b01010101), create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_sqrt_ps(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_sqrt_ps_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_sqrt_ps(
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
        check_float_array_equality(&result, &[1.8446743e19, 0.0, 1.8446743e19, 0.0, 1.8446743e19, 0.0, 1.8446743e19, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_sqrt_ps(create__mmask8_from(0b01010101), create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_sqrt_ps(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_sqrt_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_sqrt_ps(
            create__mmask8_from(0b01010101),
            create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_sqrt_ps(create__mmask8_from(0b01010101), create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_sqrt_ps(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_sqrt_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_sqrt_ps(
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
        check_float_array_equality(&result, &[f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_sqrt_ps(create__mmask8_from(0b01010101), create__m256_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_sqrt_ps(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_sqrt_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_sqrt_ps(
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
        check_float_array_equality(&result, &[f32::INFINITY, 0.0, -0.0, 0.0, f32::INFINITY, 0.0, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_sqrt_ps(create__mmask8_from(0b01010101), create__m256_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_sqrt_ps(create_random__mmask8(), create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f,avx")]
fn test_x86_avx512f_mm256_maskz_sqrt_ps_vs_unmasked_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx")) {
        return Ok(Verdict::Skipped("avx not present"));
    }
    unsafe {
        let a = create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m256_to_f32_array(_mm256_maskz_sqrt_ps(k, a));
        let plain = unpack__m256_to_f32_array(_mm256_sqrt_ps(a));
        let expected: [f32; 8] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { 0.0 });
        check_float_array_equality(&masked, &expected)
            .map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_sqrt_ps(k, a) vs _mm256_sqrt_ps(a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_ps_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_ps_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ps_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ps(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[2.236068, 2.0, 2.6457512, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ps(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ps(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ps_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ps(
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__mmask8_from(0b01010101),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        ));
        check_float_array_equality(&result, &[3.1622777, -1.0, 3.4641016, -3.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ps(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__mmask8_from(0b01010101), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ps(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ps_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ps(
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__mmask8_from(0b01010101),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        ));
        check_float_array_equality(&result, &[10.488089, 200.0, 17.606817, 400.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ps(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__mmask8_from(0b01010101), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ps(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ps_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ps(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ps(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ps(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ps_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ps(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ps(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ps(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ps(
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ps(create__m128_from([0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ps(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ps(
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ps(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__mmask8_from(0b01010101), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ps(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ps(
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ps(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ps(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ps_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ps(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ps(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ps(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ps_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ps_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ps_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ps(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ps(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ps(create_random__m128(), create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ps_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ps_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f,sse")]
fn test_x86_avx512f_mm_mask_sqrt_ps_vs_unmasked_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("sse")) {
        return Ok(Verdict::Skipped("sse not present"));
    }
    unsafe {
        let a = create__m128_from([1.0, 2.0, 3.0, 4.0]);
        let src = create__m128_from([5.0, 6.0, 7.0, 8.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m128_to_f32_array(_mm_mask_sqrt_ps(src, k, a));
        let plain = unpack__m128_to_f32_array(_mm_sqrt_ps(a));
        let src_lanes = unpack__m128_to_f32_array(src);
        let expected: [f32; 4] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { src_lanes[i] });
        check_float_array_equality(&masked, &expected)
            .map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ps(src, k, a) vs _mm_sqrt_ps(a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ps_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ps_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ps_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ps(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 1.7320508, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_sqrt_ps(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ps(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ps_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ps(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 1.4142135, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ps(create__mmask8_from(0b01010101), create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ps(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ps_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ps(
            create__mmask8_from(0b01010101),
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
        ));
        check_float_array_equality(&result, &[10.0, 0.0, 17.320509, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ps(create__mmask8_from(0b01010101), create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ps(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ps_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ps(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, 0.0, f32::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ps(create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ps(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ps_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ps(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[1.8446743e19, 0.0, 1.8446743e19, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ps(create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ps(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ps(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_sqrt_ps(create__mmask8_from(0b01010101), create__m128_from([0.0, 0.0, 0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ps(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ps(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, 0.0, f32::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ps(create__mmask8_from(0b01010101), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ps(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ps(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, 0.0, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ps(create__mmask8_from(0b01010101), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ps(create_random__mmask8(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f,sse")]
fn test_x86_avx512f_mm_maskz_sqrt_ps_vs_unmasked_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("sse")) {
        return Ok(Verdict::Skipped("sse not present"));
    }
    unsafe {
        let a = create__m128_from([1.0, 2.0, 3.0, 4.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m128_to_f32_array(_mm_maskz_sqrt_ps(k, a));
        let plain = unpack__m128_to_f32_array(_mm_sqrt_ps(a));
        let expected: [f32; 4] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { 0.0 });
        check_float_array_equality(&masked, &expected)
            .map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ps(k, a) vs _mm_sqrt_ps(a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ps_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ps_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_pd_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_pd(create__m512d_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
        ])));
        check_float_array_equality(
            &result,
            &[
                1.0,
                1.4142135623730951,
                1.7320508075688772,
                2.0,
                2.23606797749979,
                2.449489742783178,
                2.6457513110645907,
                2.8284271247461903,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_sqrt_pd(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_pd(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_pd_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_pd(create__m512d_from([
            0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64,
        ])));
        check_float_array_equality(&result, &[0.0, f64::NAN, 1.4142135623730951, f64::NAN, 2.0, f64::NAN, 2.449489742783178, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_pd(create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_pd(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_pd_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_pd(create__m512d_from([
            100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
        ])));
        check_float_array_equality(&result, &[10.0, 14.142135623730951, 17.320508075688775, 20.0, 22.360679774997898, 24.49489742783178, 26.457513110645905, 28.284271247461902]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_pd(create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_pd(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_pd_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_pd(create__m512d_from([
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
        ])));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_pd(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_pd(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_pd_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_pd(create__m512d_from([
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
        ])));
        check_float_array_equality(&result, &[1.3407807929942596e154, 1.3407807929942596e154, 1.3407807929942596e154, 1.3407807929942596e154, 1.3407807929942596e154, 1.3407807929942596e154, 1.3407807929942596e154, 1.3407807929942596e154]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_pd(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_pd(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_pd_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_pd(create__m512d_from([
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ])));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_sqrt_pd(create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_pd(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_pd_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_pd(create__m512d_from([
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
        ])));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_pd(create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_pd(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_pd(create__m512d_from([
            f64::INFINITY,
            f64::NEG_INFINITY,
            -0.0,
            f64::MIN_POSITIVE / 2.0,
            f64::INFINITY,
            f64::NEG_INFINITY,
            -0.0,
            f64::MIN_POSITIVE / 2.0,
        ])));
        check_float_array_equality(&result, &[f64::INFINITY, f64::NAN, -0.0, 1.0547686614863e-154, f64::INFINITY, f64::NAN, -0.0, 1.0547686614863e-154]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_pd(create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_pd(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f,avx")]
fn test_x86_avx512f_mm512_sqrt_pd_vs_narrow_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx")) {
        return Ok(Verdict::Skipped("avx not present"));
    }
    unsafe {
        let a_wide = create__m512d_from([1.0f64, 2.0f64, 3.0f64, 4.0f64, 5.0f64, 6.0f64, 7.0f64, 8.0f64]);
        let a_narrow = create__m256d_from([1.0f64, 2.0f64, 3.0f64, 4.0f64]);
        let wide = unpack__m512d_to_f64_array(_mm512_sqrt_pd(a_wide));
        let narrow = unpack__m256d_to_f64_array(_mm256_sqrt_pd(a_narrow));
        check_float_array_equality(&wide[..4], &narrow)
            .map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_pd(a_wide) vs _mm256_sqrt_pd(a_narrow)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_pd_vs_narrow() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_pd_vs_narrow_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_pd_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_pd(
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0, 3.3166247903554, 4.0, 3.605551275463989, 6.0, 3.872983346207417, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_pd(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_pd(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_pd_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_pd(
            create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]),
            create__mmask8_from(0b01010101),
            create__m512d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64, 14.0f64, 5.0f64, 16.0f64, 3.0f64]),
        ));
        check_float_array_equality(&result, &[3.1622776601683795, -1.0, 3.4641016151377544, -3.0, 3.7416573867739413, -5.0, 4.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_pd(create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]), create__mmask8_from(0b01010101), create__m512d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64, 14.0f64, 5.0f64, 16.0f64, 3.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_pd(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_pd_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_pd(
            create__m512d_from([
                100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
            ]),
            create__mmask8_from(0b01010101),
            create__m512d_from([
                110.0f64, 210.0f64, 310.0f64, 410.0f64, 510.0f64, 610.0f64, 710.0f64, 810.0f64,
            ]),
        ));
        check_float_array_equality(&result, &[10.488088481701515, 200.0, 17.60681686165901, 400.0, 22.58317958127243, 600.0, 26.645825188948457, 800.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_pd(create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]), create__mmask8_from(0b01010101), create__m512d_from([110.0f64, 210.0f64, 310.0f64, 410.0f64, 510.0f64, 610.0f64, 710.0f64, 810.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_pd(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_pd_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_pd(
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
        check_float_array_equality(&result, &[f64::NAN, -1.7976931348623157e308, f64::NAN, -1.7976931348623157e308, f64::NAN, -1.7976931348623157e308, f64::NAN, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_pd(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_pd(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_pd_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_pd(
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
        check_float_array_equality(&result, &[1.3407807929942596e154, 1.7976931348623157e308, 1.3407807929942596e154, 1.7976931348623157e308, 1.3407807929942596e154, 1.7976931348623157e308, 1.3407807929942596e154, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_pd(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_pd(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_pd_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_pd(
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_pd(create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_pd(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_pd_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_pd(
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
        check_float_array_equality(&result, &[f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_pd(create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]), create__mmask8_from(0b01010101), create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_pd(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_pd(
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
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY, -0.0, 1.1125369292536007e-308, f64::INFINITY, -f64::INFINITY, -0.0, 1.1125369292536007e-308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_pd(create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_pd(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_pd_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_pd(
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
        check_float_array_equality(&result, &[1.3407807929942596e154, -1.7976931348623157e308, 1.3407807929942596e154, -1.7976931348623157e308, 1.3407807929942596e154, -1.7976931348623157e308, 1.3407807929942596e154, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_pd(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_pd(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_pd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_pd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_pd_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_pd(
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
        check_float_array_equality(&result, &[f64::NAN, 1.7976931348623157e308, f64::NAN, 1.7976931348623157e308, f64::NAN, 1.7976931348623157e308, f64::NAN, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_pd(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_pd(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_pd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_pd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_pd_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let src = create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m512d_to_f64_array(_mm512_mask_sqrt_pd(src, k, a));
        let plain = unpack__m512d_to_f64_array(_mm512_sqrt_pd(a));
        let src_lanes = unpack__m512d_to_f64_array(src);
        let expected: [f64; 8] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { src_lanes[i] });
        check_float_array_equality(&masked, &expected)
            .map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_pd(src, k, a) vs _mm512_sqrt_pd(a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_pd_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_pd_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_pd_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 1.7320508075688772, 0.0, 2.23606797749979, 0.0, 2.6457513110645907, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_pd(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_pd_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 1.4142135623730951, 0.0, 2.0, 0.0, 2.449489742783178, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_pd(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_pd_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m512d_from([
                100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
            ]),
        ));
        check_float_array_equality(&result, &[10.0, 0.0, 17.320508075688775, 0.0, 22.360679774997898, 0.0, 26.457513110645905, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_pd(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_pd_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_pd(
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
        check_float_array_equality(&result, &[f64::NAN, 0.0, f64::NAN, 0.0, f64::NAN, 0.0, f64::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_pd(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_pd_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_pd(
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
        check_float_array_equality(&result, &[1.3407807929942596e154, 0.0, 1.3407807929942596e154, 0.0, 1.3407807929942596e154, 0.0, 1.3407807929942596e154, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_pd(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_pd_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_pd(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_pd_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_pd(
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
        check_float_array_equality(&result, &[f64::NAN, 0.0, f64::NAN, 0.0, f64::NAN, 0.0, f64::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_pd(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_pd(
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
        check_float_array_equality(&result, &[f64::INFINITY, 0.0, -0.0, 0.0, f64::INFINITY, 0.0, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_pd(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_pd_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_pd(k, a));
        let plain = unpack__m512d_to_f64_array(_mm512_sqrt_pd(a));
        let expected: [f64; 8] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { 0.0 });
        check_float_array_equality(&masked, &expected)
            .map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_pd(k, a) vs _mm512_sqrt_pd(a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_pd_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_pd_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_pd_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_sqrt_pd(
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m256d_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[2.23606797749979, 2.0, 2.6457513110645907, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_pd(create__m256d_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m256d_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_pd(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_pd_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_sqrt_pd(
            create__m256d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64]),
            create__mmask8_from(0b01010101),
            create__m256d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64]),
        ));
        check_float_array_equality(&result, &[3.1622776601683795, -1.0, 3.4641016151377544, -3.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_pd(create__m256d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64]), create__mmask8_from(0b01010101), create__m256d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_pd(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_pd_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_sqrt_pd(
            create__m256d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64]),
            create__mmask8_from(0b01010101),
            create__m256d_from([110.0f64, 210.0f64, 310.0f64, 410.0f64]),
        ));
        check_float_array_equality(&result, &[10.488088481701515, 200.0, 17.60681686165901, 400.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_pd(create__m256d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64]), create__mmask8_from(0b01010101), create__m256d_from([110.0f64, 210.0f64, 310.0f64, 410.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_pd(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_pd_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_sqrt_pd(
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, -1.7976931348623157e308, f64::NAN, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_pd(create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_pd(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_pd_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_sqrt_pd(
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.3407807929942596e154, 1.7976931348623157e308, 1.3407807929942596e154, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_pd(create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_pd(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_sqrt_pd(
            create__m256d_from([0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m256d_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_pd(create__m256d_from([0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m256d_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_pd(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_sqrt_pd(
            create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]),
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN, f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_pd(create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]), create__mmask8_from(0b01010101), create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_pd(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_sqrt_pd(
            create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]),
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY, -0.0, 1.1125369292536007e-308]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_pd(create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_pd(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_pd_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_sqrt_pd(
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.3407807929942596e154, -1.7976931348623157e308, 1.3407807929942596e154, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_pd(create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_pd(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_pd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_pd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_sqrt_pd_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_sqrt_pd(
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, 1.7976931348623157e308, f64::NAN, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_pd(create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_sqrt_pd(create_random__m256d(), create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_pd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_pd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f,avx")]
fn test_x86_avx512f_mm256_mask_sqrt_pd_vs_unmasked_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx")) {
        return Ok(Verdict::Skipped("avx not present"));
    }
    unsafe {
        let a = create__m256d_from([1.0, 2.0, 3.0, 4.0]);
        let src = create__m256d_from([5.0, 6.0, 7.0, 8.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m256d_to_f64_array(_mm256_mask_sqrt_pd(src, k, a));
        let plain = unpack__m256d_to_f64_array(_mm256_sqrt_pd(a));
        let src_lanes = unpack__m256d_to_f64_array(src);
        let expected: [f64; 4] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { src_lanes[i] });
        check_float_array_equality(&masked, &expected)
            .map_err(|e| crate::cpu::with_call(e, "_mm256_mask_sqrt_pd(src, k, a) vs _mm256_sqrt_pd(a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_sqrt_pd_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_sqrt_pd_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_sqrt_pd_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 1.7320508075688772, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m256d_from([1.0, 2.0, 3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_sqrt_pd(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_sqrt_pd_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m256d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 1.4142135623730951, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m256d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_sqrt_pd(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_sqrt_pd_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m256d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64]),
        ));
        check_float_array_equality(&result, &[10.0, 0.0, 17.320508075688775, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m256d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_sqrt_pd(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_sqrt_pd_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, 0.0, f64::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_sqrt_pd(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_sqrt_pd_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.3407807929942596e154, 0.0, 1.3407807929942596e154, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_sqrt_pd(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_sqrt_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m256d_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m256d_from([0.0, 0.0, 0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_sqrt_pd(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_sqrt_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, 0.0, f64::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_sqrt_pd(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_sqrt_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, 0.0, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_sqrt_pd(create_random__mmask8(), create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f,avx")]
fn test_x86_avx512f_mm256_maskz_sqrt_pd_vs_unmasked_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx")) {
        return Ok(Verdict::Skipped("avx not present"));
    }
    unsafe {
        let a = create__m256d_from([1.0, 2.0, 3.0, 4.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m256d_to_f64_array(_mm256_maskz_sqrt_pd(k, a));
        let plain = unpack__m256d_to_f64_array(_mm256_sqrt_pd(a));
        let expected: [f64; 4] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { 0.0 });
        check_float_array_equality(&masked, &expected)
            .map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_sqrt_pd(k, a) vs _mm256_sqrt_pd(a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_sqrt_pd_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_sqrt_pd_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_pd_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_pd(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.7320508075688772, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_pd(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_pd(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_pd_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_pd(
            create__m128d_from([0.0f64, -1.0f64]),
            create__mmask8_from(0b01010101),
            create__m128d_from([10.0f64, 9.0f64]),
        ));
        check_float_array_equality(&result, &[3.1622776601683795, -1.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_pd(create__m128d_from([0.0f64, -1.0f64]), create__mmask8_from(0b01010101), create__m128d_from([10.0f64, 9.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_pd(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_pd_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_pd(
            create__m128d_from([100.0f64, 200.0f64]),
            create__mmask8_from(0b01010101),
            create__m128d_from([110.0f64, 210.0f64]),
        ));
        check_float_array_equality(&result, &[10.488088481701515, 200.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_pd(create__m128d_from([100.0f64, 200.0f64]), create__mmask8_from(0b01010101), create__m128d_from([110.0f64, 210.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_pd(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_pd_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_pd(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_pd(create__m128d_from([f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_pd(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_pd_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_pd(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.3407807929942596e154, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_pd(create__m128d_from([f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_pd(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_pd(
            create__m128d_from([0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_pd(create__m128d_from([0.0, 0.0]), create__mmask8_from(0b01010101), create__m128d_from([0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_pd(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_pd(
            create__m128d_from([f64::NAN, f64::NAN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_pd(create__m128d_from([f64::NAN, f64::NAN]), create__mmask8_from(0b01010101), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_pd(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_pd(
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_pd(create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__mmask8_from(0b01010101), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_pd(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_pd_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_pd(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.3407807929942596e154, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_pd(create__m128d_from([f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_pd(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_pd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_pd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_pd_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_pd(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_pd(create__m128d_from([f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_pd(create_random__m128d(), create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_pd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_pd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f,sse2")]
fn test_x86_avx512f_mm_mask_sqrt_pd_vs_unmasked_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("sse2")) {
        return Ok(Verdict::Skipped("sse2 not present"));
    }
    unsafe {
        let a = create__m128d_from([1.0, 2.0]);
        let src = create__m128d_from([3.0, 4.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m128d_to_f64_array(_mm_mask_sqrt_pd(src, k, a));
        let plain = unpack__m128d_to_f64_array(_mm_sqrt_pd(a));
        let src_lanes = unpack__m128d_to_f64_array(src);
        let expected: [f64; 2] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { src_lanes[i] });
        check_float_array_equality(&masked, &expected)
            .map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_pd(src, k, a) vs _mm_sqrt_pd(a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_pd_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_pd_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_pd_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_pd(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_pd_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0f64, -1.0f64]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m128d_from([0.0f64, -1.0f64]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_pd(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_pd_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m128d_from([100.0f64, 200.0f64]),
        ));
        check_float_array_equality(&result, &[10.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m128d_from([100.0f64, 200.0f64]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_pd(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_pd_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_pd(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_pd_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.3407807929942596e154, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_pd(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m128d_from([0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_pd(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m128d_from([f64::NAN, f64::NAN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_pd(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_pd(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_pd(create__mmask8_from(0b01010101), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_pd(create_random__mmask8(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f,sse2")]
fn test_x86_avx512f_mm_maskz_sqrt_pd_vs_unmasked_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("sse2")) {
        return Ok(Verdict::Skipped("sse2 not present"));
    }
    unsafe {
        let a = create__m128d_from([1.0, 2.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m128d_to_f64_array(_mm_maskz_sqrt_pd(k, a));
        let plain = unpack__m128d_to_f64_array(_mm_sqrt_pd(a));
        let expected: [f64; 2] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { 0.0 });
        check_float_array_equality(&masked, &expected)
            .map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_pd(k, a) vs _mm_sqrt_pd(a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_pd_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_pd_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_ps_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_round_ps::<8>(create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ])));
        check_float_array_equality(&result, &[1.0, 1.4142135, 1.7320508, 2.0, 2.236068, 2.4494898, 2.6457512, 2.828427, 3.0, 3.1622777, 3.3166249, 3.4641016, 3.6055512, 3.7416575, 3.8729835, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_round_ps::<8>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_ps::<8>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_ps_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_round_ps::<8>(create__m512_from([
            0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32,
            4.0f32, -5.0f32, 6.0f32, -7.0f32,
        ])));
        check_float_array_equality(&result, &[0.0, f32::NAN, 1.4142135, f32::NAN, 2.0, f32::NAN, 2.4494898, f32::NAN, 0.0, f32::NAN, 1.4142135, f32::NAN, 2.0, f32::NAN, 2.4494898, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_round_ps::<8>(create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_ps::<8>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_ps_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_round_ps::<8>(create__m512_from([
            100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32,
            1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32,
        ])));
        check_float_array_equality(&result, &[10.0, 14.142136, 17.320509, 20.0, 22.36068, 24.494898, 26.457514, 28.284271, 30.0, 31.622776, 33.16625, 34.641018, 36.05551, 37.416573, 38.72983, 40.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_round_ps::<8>(create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_ps::<8>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_ps_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_round_ps::<8>(create__m512_from([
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
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_round_ps::<8>(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_ps::<8>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_ps_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_round_ps::<8>(create__m512_from([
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
        check_float_array_equality(&result, &[1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19, 1.8446743e19]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_round_ps::<8>(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_ps::<8>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_round_ps::<8>(create__m512_from([
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ])));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_round_ps::<8>(create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_ps::<8>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_round_ps::<8>(create__m512_from([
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
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_round_ps::<8>(create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_ps::<8>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_round_ps::<8>(create__m512_from([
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
        check_float_array_equality(&result, &[f32::INFINITY, f32::NAN, -0.0, 7.666467e-20, f32::INFINITY, f32::NAN, -0.0, 7.666467e-20, f32::INFINITY, f32::NAN, -0.0, 7.666467e-20, f32::INFINITY, f32::NAN, -0.0, 7.666467e-20]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_round_ps::<8>(create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_ps::<8>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_ps_imm_4_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_round_ps::<4>(create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ])));
        check_float_array_equality(&result, &[1.0, 1.4142135, 1.7320508, 2.0, 2.236068, 2.4494898, 2.6457512, 2.828427, 3.0, 3.1622777, 3.3166249, 3.4641016, 3.6055512, 3.7416575, 3.8729835, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_round_ps::<4>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_ps::<4>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_ps_imm_4() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_ps_imm_4_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_ps_imm_11_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_sqrt_round_ps::<11>(create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ])));
        check_float_array_equality(&result, &[1.0, 1.4142135, 1.7320508, 2.0, 2.2360678, 2.4494896, 2.6457512, 2.828427, 3.0, 3.1622775, 3.3166246, 3.4641016, 3.6055512, 3.7416573, 3.8729832, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_round_ps::<11>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_ps::<11>(create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_ps_imm_11() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_ps_imm_11_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_ps_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_round_ps::<8>(
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        ));
        check_float_array_equality(&result, &[4.1231055, 2.0, 4.358899, 4.0, 4.582576, 6.0, 4.7958317, 8.0, 5.0, 10.0, 5.196152, 12.0, 5.3851647, 14.0, 5.5677643, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_ps::<8>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__mmask16_from(0b0101010101010101), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_ps::<8>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_ps_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_round_ps::<8>(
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
        check_float_array_equality(&result, &[3.1622777, -1.0, 3.4641016, -3.0, 3.7416575, -5.0, 4.0, -7.0, 3.1622777, -1.0, 3.4641016, -3.0, 3.7416575, -5.0, 4.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_ps::<8>(create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]), create__mmask16_from(0b0101010101010101), create__m512_from([10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32, 10.0f32, 9.0f32, 12.0f32, 7.0f32, 14.0f32, 5.0f32, 16.0f32, 3.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_ps::<8>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_ps_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_round_ps::<8>(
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
        check_float_array_equality(&result, &[10.488089, 200.0, 17.606817, 400.0, 22.58318, 600.0, 26.645824, 800.0, 30.166206, 1000.0, 33.31666, 1200.0, 36.193924, 1400.0, 38.85872, 1600.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_ps::<8>(create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]), create__mmask16_from(0b0101010101010101), create__m512_from([110.0f32, 210.0f32, 310.0f32, 410.0f32, 510.0f32, 610.0f32, 710.0f32, 810.0f32, 910.0f32, 1010.0f32, 1110.0f32, 1210.0f32, 1310.0f32, 1410.0f32, 1510.0f32, 1610.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_ps::<8>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_ps_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_round_ps::<8>(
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
        check_float_array_equality(&result, &[f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38, f32::NAN, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_ps::<8>(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_ps::<8>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_ps_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_round_ps::<8>(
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
        check_float_array_equality(&result, &[1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38, 1.8446743e19, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_ps::<8>(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_ps::<8>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_round_ps::<8>(
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_ps::<8>(create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__mmask16_from(0b0101010101010101), create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_ps::<8>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_round_ps::<8>(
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
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_ps::<8>(create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_ps::<8>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_round_ps::<8>(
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
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39, f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39, f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39, f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_ps::<8>(create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_ps::<8>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_ps_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_round_ps::<8>(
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
        check_float_array_equality(&result, &[1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38, 1.8446743e19, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_ps::<8>(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_ps::<8>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_ps_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_ps_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_ps_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_round_ps::<8>(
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
        check_float_array_equality(&result, &[f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38, f32::NAN, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_ps::<8>(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask16_from(0b0101010101010101), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_ps::<8>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_ps_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_ps_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_ps_imm_4_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_round_ps::<4>(
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        ));
        check_float_array_equality(&result, &[4.1231055, 2.0, 4.358899, 4.0, 4.582576, 6.0, 4.7958317, 8.0, 5.0, 10.0, 5.196152, 12.0, 5.3851647, 14.0, 5.5677643, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_ps::<4>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__mmask16_from(0b0101010101010101), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_ps::<4>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_ps_imm_4() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_ps_imm_4_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_ps_imm_11_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_sqrt_round_ps::<11>(
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
            ]),
        ));
        check_float_array_equality(&result, &[4.1231055, 2.0, 4.3588986, 4.0, 4.5825753, 6.0, 4.795831, 8.0, 5.0, 10.0, 5.196152, 12.0, 5.3851647, 14.0, 5.5677643, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_ps::<11>(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__mmask16_from(0b0101010101010101), create__m512_from([17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_ps::<11>(create_random__m512(), create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_ps_imm_11() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_ps_imm_11_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_ps_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ]);
        let src = create__m512_from([
            17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0,
        ]);
        let k = create__mmask16_from(0b0101010101010101);
        let masked = unpack__m512_to_f32_array(_mm512_mask_sqrt_round_ps::<8>(src, k, a));
        let plain = unpack__m512_to_f32_array(_mm512_sqrt_round_ps::<8>(a));
        let src_lanes = unpack__m512_to_f32_array(src);
        let expected: [f32; 16] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { src_lanes[i] });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_sqrt_round_ps::<8>(src, k, a) vs _mm512_sqrt_round_ps::<8>(a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_ps_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_ps_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_round_ps::<8>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 1.7320508, 0.0, 2.236068, 0.0, 2.6457512, 0.0, 3.0, 0.0, 3.3166249, 0.0, 3.6055512, 0.0, 3.8729835, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_ps::<8>(create__mmask16_from(0b0101010101010101), create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_ps::<8>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_round_ps::<8>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32,
                4.0f32, -5.0f32, 6.0f32, -7.0f32,
            ]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 1.4142135, 0.0, 2.0, 0.0, 2.4494898, 0.0, 0.0, 0.0, 1.4142135, 0.0, 2.0, 0.0, 2.4494898, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_ps::<8>(create__mmask16_from(0b0101010101010101), create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_ps::<8>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_round_ps::<8>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32,
                1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32,
            ]),
        ));
        check_float_array_equality(&result, &[10.0, 0.0, 17.320509, 0.0, 22.36068, 0.0, 26.457514, 0.0, 30.0, 0.0, 33.16625, 0.0, 36.05551, 0.0, 38.72983, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_ps::<8>(create__mmask16_from(0b0101010101010101), create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_ps::<8>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_round_ps::<8>(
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
        check_float_array_equality(&result, &[f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_ps::<8>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_ps::<8>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_round_ps::<8>(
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
        check_float_array_equality(&result, &[1.8446743e19, 0.0, 1.8446743e19, 0.0, 1.8446743e19, 0.0, 1.8446743e19, 0.0, 1.8446743e19, 0.0, 1.8446743e19, 0.0, 1.8446743e19, 0.0, 1.8446743e19, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_ps::<8>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_ps::<8>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_round_ps::<8>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_ps::<8>(create__mmask16_from(0b0101010101010101), create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_ps::<8>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_round_ps::<8>(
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
        check_float_array_equality(&result, &[f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0, f32::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_ps::<8>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_ps::<8>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_round_ps::<8>(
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
        check_float_array_equality(&result, &[f32::INFINITY, 0.0, -0.0, 0.0, f32::INFINITY, 0.0, -0.0, 0.0, f32::INFINITY, 0.0, -0.0, 0.0, f32::INFINITY, 0.0, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_ps::<8>(create__mmask16_from(0b0101010101010101), create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_ps::<8>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_imm_4_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_round_ps::<4>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 1.7320508, 0.0, 2.236068, 0.0, 2.6457512, 0.0, 3.0, 0.0, 3.3166249, 0.0, 3.6055512, 0.0, 3.8729835, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_ps::<4>(create__mmask16_from(0b0101010101010101), create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_ps::<4>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_imm_4() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_ps_imm_4_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_imm_11_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_sqrt_round_ps::<11>(
            create__mmask16_from(0b0101010101010101),
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 1.7320508, 0.0, 2.2360678, 0.0, 2.6457512, 0.0, 3.0, 0.0, 3.3166246, 0.0, 3.6055512, 0.0, 3.8729832, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_ps::<11>(create__mmask16_from(0b0101010101010101), create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_ps::<11>(create_random__mmask16(), create_random__m512());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_imm_11() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_ps_imm_11_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        ]);
        let k = create__mmask16_from(0b0101010101010101);
        let masked = unpack__m512_to_f32_array(_mm512_maskz_sqrt_round_ps::<8>(k, a));
        let plain = unpack__m512_to_f32_array(_mm512_sqrt_round_ps::<8>(a));
        let expected: [f32; 16] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { 0.0 });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_maskz_sqrt_round_ps::<8>(k, a) vs _mm512_sqrt_round_ps::<8>(a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_ps_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_ps_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_pd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_round_pd::<8>(create__m512d_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
        ])));
        check_float_array_equality(
            &result,
            &[
                1.0,
                1.4142135623730951,
                1.7320508075688772,
                2.0,
                2.23606797749979,
                2.449489742783178,
                2.6457513110645907,
                2.8284271247461903,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_sqrt_round_pd::<8>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_pd::<8>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_pd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_round_pd::<8>(create__m512d_from([
            0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64,
        ])));
        check_float_array_equality(&result, &[0.0, f64::NAN, 1.4142135623730951, f64::NAN, 2.0, f64::NAN, 2.449489742783178, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_round_pd::<8>(create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_pd::<8>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_pd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_round_pd::<8>(create__m512d_from([
            100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
        ])));
        check_float_array_equality(&result, &[10.0, 14.142135623730951, 17.320508075688775, 20.0, 22.360679774997898, 24.49489742783178, 26.457513110645905, 28.284271247461902]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_round_pd::<8>(create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_pd::<8>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_pd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_round_pd::<8>(create__m512d_from([
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
            f64::MIN,
        ])));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_round_pd::<8>(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_pd::<8>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_pd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_round_pd::<8>(create__m512d_from([
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
        ])));
        check_float_array_equality(&result, &[1.3407807929942596e154, 1.3407807929942596e154, 1.3407807929942596e154, 1.3407807929942596e154, 1.3407807929942596e154, 1.3407807929942596e154, 1.3407807929942596e154, 1.3407807929942596e154]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_round_pd::<8>(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_pd::<8>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_round_pd::<8>(create__m512d_from([
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ])));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_sqrt_round_pd::<8>(create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_pd::<8>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_round_pd::<8>(create__m512d_from([
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
            f64::NAN,
        ])));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_round_pd::<8>(create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_pd::<8>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_round_pd::<8>(create__m512d_from([
            f64::INFINITY,
            f64::NEG_INFINITY,
            -0.0,
            f64::MIN_POSITIVE / 2.0,
            f64::INFINITY,
            f64::NEG_INFINITY,
            -0.0,
            f64::MIN_POSITIVE / 2.0,
        ])));
        check_float_array_equality(&result, &[f64::INFINITY, f64::NAN, -0.0, 1.0547686614863e-154, f64::INFINITY, f64::NAN, -0.0, 1.0547686614863e-154]).map_err(|e| crate::cpu::with_call(e, "_mm512_sqrt_round_pd::<8>(create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_pd::<8>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_pd_imm_4_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_round_pd::<4>(create__m512d_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
        ])));
        check_float_array_equality(
            &result,
            &[
                1.0,
                1.4142135623730951,
                1.7320508075688772,
                2.0,
                2.23606797749979,
                2.449489742783178,
                2.6457513110645907,
                2.8284271247461903,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_sqrt_round_pd::<4>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_pd::<4>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_pd_imm_4() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_pd_imm_4_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_sqrt_round_pd_imm_11_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_sqrt_round_pd::<11>(create__m512d_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
        ])));
        check_float_array_equality(
            &result,
            &[
                1.0,
                1.414213562373095,
                1.7320508075688772,
                2.0,
                2.2360679774997894,
                2.449489742783178,
                2.6457513110645903,
                2.82842712474619,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_sqrt_round_pd::<11>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_sqrt_round_pd::<11>(create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_sqrt_round_pd_imm_11() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_sqrt_round_pd_imm_11_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_pd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_round_pd::<8>(
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0, 3.3166247903554, 4.0, 3.605551275463989, 6.0, 3.872983346207417, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_pd::<8>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_pd::<8>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_pd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_round_pd::<8>(
            create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]),
            create__mmask8_from(0b01010101),
            create__m512d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64, 14.0f64, 5.0f64, 16.0f64, 3.0f64]),
        ));
        check_float_array_equality(&result, &[3.1622776601683795, -1.0, 3.4641016151377544, -3.0, 3.7416573867739413, -5.0, 4.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_pd::<8>(create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]), create__mmask8_from(0b01010101), create__m512d_from([10.0f64, 9.0f64, 12.0f64, 7.0f64, 14.0f64, 5.0f64, 16.0f64, 3.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_pd::<8>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_pd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_round_pd::<8>(
            create__m512d_from([
                100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
            ]),
            create__mmask8_from(0b01010101),
            create__m512d_from([
                110.0f64, 210.0f64, 310.0f64, 410.0f64, 510.0f64, 610.0f64, 710.0f64, 810.0f64,
            ]),
        ));
        check_float_array_equality(&result, &[10.488088481701515, 200.0, 17.60681686165901, 400.0, 22.58317958127243, 600.0, 26.645825188948457, 800.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_pd::<8>(create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]), create__mmask8_from(0b01010101), create__m512d_from([110.0f64, 210.0f64, 310.0f64, 410.0f64, 510.0f64, 610.0f64, 710.0f64, 810.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_pd::<8>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_pd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_round_pd::<8>(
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
        check_float_array_equality(&result, &[f64::NAN, -1.7976931348623157e308, f64::NAN, -1.7976931348623157e308, f64::NAN, -1.7976931348623157e308, f64::NAN, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_pd::<8>(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_pd::<8>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_pd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_round_pd::<8>(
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
        check_float_array_equality(&result, &[1.3407807929942596e154, 1.7976931348623157e308, 1.3407807929942596e154, 1.7976931348623157e308, 1.3407807929942596e154, 1.7976931348623157e308, 1.3407807929942596e154, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_pd::<8>(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_pd::<8>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_round_pd::<8>(
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_pd::<8>(create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_pd::<8>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_round_pd::<8>(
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
        check_float_array_equality(&result, &[f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_pd::<8>(create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]), create__mmask8_from(0b01010101), create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_pd::<8>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_round_pd::<8>(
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
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY, -0.0, 1.1125369292536007e-308, f64::INFINITY, -f64::INFINITY, -0.0, 1.1125369292536007e-308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_pd::<8>(create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_pd::<8>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_pd_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_round_pd::<8>(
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
        check_float_array_equality(&result, &[1.3407807929942596e154, -1.7976931348623157e308, 1.3407807929942596e154, -1.7976931348623157e308, 1.3407807929942596e154, -1.7976931348623157e308, 1.3407807929942596e154, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_pd::<8>(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_pd::<8>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_pd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_pd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_pd_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_round_pd::<8>(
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
        check_float_array_equality(&result, &[f64::NAN, 1.7976931348623157e308, f64::NAN, 1.7976931348623157e308, f64::NAN, 1.7976931348623157e308, f64::NAN, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_pd::<8>(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_pd::<8>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_pd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_pd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_pd_imm_4_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_round_pd::<4>(
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0, 3.3166247903554, 4.0, 3.605551275463989, 6.0, 3.872983346207417, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_pd::<4>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_sqrt_round_pd::<4>(create_random__m512d(), create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_pd_imm_4() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_pd_imm_4_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_pd_imm_11_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_sqrt_round_pd::<11>(
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0, 3.3166247903554, 4.0, 3.605551275463989, 6.0, 3.8729833462074166, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_sqrt_round_pd::<11>(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_sqrt_round_pd::<11>(
                create_random__m512d(),
                create_random__mmask8(),
                create_random__m512d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_pd_imm_11() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_pd_imm_11_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_sqrt_round_pd_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let src = create__m512d_from([9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m512d_to_f64_array(_mm512_mask_sqrt_round_pd::<8>(src, k, a));
        let plain = unpack__m512d_to_f64_array(_mm512_sqrt_round_pd::<8>(a));
        let src_lanes = unpack__m512d_to_f64_array(src);
        let expected: [f64; 8] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { src_lanes[i] });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_sqrt_round_pd::<8>(src, k, a) vs _mm512_sqrt_round_pd::<8>(a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_sqrt_round_pd_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_sqrt_round_pd_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_round_pd::<8>(
            create__mmask8_from(0b01010101),
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 1.7320508075688772, 0.0, 2.23606797749979, 0.0, 2.6457513110645907, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_pd::<8>(create__mmask8_from(0b01010101), create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_pd::<8>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_round_pd::<8>(
            create__mmask8_from(0b01010101),
            create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 1.4142135623730951, 0.0, 2.0, 0.0, 2.449489742783178, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_pd::<8>(create__mmask8_from(0b01010101), create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_pd::<8>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_round_pd::<8>(
            create__mmask8_from(0b01010101),
            create__m512d_from([
                100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
            ]),
        ));
        check_float_array_equality(&result, &[10.0, 0.0, 17.320508075688775, 0.0, 22.360679774997898, 0.0, 26.457513110645905, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_pd::<8>(create__mmask8_from(0b01010101), create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_pd::<8>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_round_pd::<8>(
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
        check_float_array_equality(&result, &[f64::NAN, 0.0, f64::NAN, 0.0, f64::NAN, 0.0, f64::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_pd::<8>(create__mmask8_from(0b01010101), create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_pd::<8>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_round_pd::<8>(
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
        check_float_array_equality(&result, &[1.3407807929942596e154, 0.0, 1.3407807929942596e154, 0.0, 1.3407807929942596e154, 0.0, 1.3407807929942596e154, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_pd::<8>(create__mmask8_from(0b01010101), create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_pd::<8>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_round_pd::<8>(
            create__mmask8_from(0b01010101),
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_pd::<8>(create__mmask8_from(0b01010101), create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_pd::<8>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_round_pd::<8>(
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
        check_float_array_equality(&result, &[f64::NAN, 0.0, f64::NAN, 0.0, f64::NAN, 0.0, f64::NAN, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_pd::<8>(create__mmask8_from(0b01010101), create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_pd::<8>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_round_pd::<8>(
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
        check_float_array_equality(&result, &[f64::INFINITY, 0.0, -0.0, 0.0, f64::INFINITY, 0.0, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_pd::<8>(create__mmask8_from(0b01010101), create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_pd::<8>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_imm_4_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_round_pd::<4>(
            create__mmask8_from(0b01010101),
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 1.7320508075688772, 0.0, 2.23606797749979, 0.0, 2.6457513110645907, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_pd::<4>(create__mmask8_from(0b01010101), create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_pd::<4>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_imm_4() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_pd_imm_4_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_imm_11_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_round_pd::<11>(
            create__mmask8_from(0b01010101),
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 1.7320508075688772, 0.0, 2.2360679774997894, 0.0, 2.6457513110645903, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_sqrt_round_pd::<11>(create__mmask8_from(0b01010101), create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_sqrt_round_pd::<11>(create_random__mmask8(), create_random__m512d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_imm_11() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_pd_imm_11_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_vs_unmasked_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        let k = create__mmask8_from(0b01010101);
        let masked = unpack__m512d_to_f64_array(_mm512_maskz_sqrt_round_pd::<8>(k, a));
        let plain = unpack__m512d_to_f64_array(_mm512_sqrt_round_pd::<8>(a));
        let expected: [f64; 8] = core::array::from_fn(|i| if (k >> i) & 1 == 1 { plain[i] } else { 0.0 });
        check_float_array_equality(&masked, &expected).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_maskz_sqrt_round_pd::<8>(k, a) vs _mm512_sqrt_round_pd::<8>(a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_sqrt_round_pd_vs_unmasked() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_sqrt_round_pd_vs_unmasked_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ss_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ss(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
            create__m128_from([9.0, 10.0, 11.0, 12.0]),
        ));
        check_float_array_equality(&result, &[3.0, 6.0, 7.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ss(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128_from([5.0, 6.0, 7.0, 8.0]), create__m128_from([9.0, 10.0, 11.0, 12.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ss(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ss() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ss_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ss_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ss(
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__mmask8_from(0b01010101),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
            create__m128_from([20.0f32, 19.0f32, 22.0f32, 17.0f32]),
        ));
        check_float_array_equality(&result, &[4.472136, 9.0, 12.0, 7.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ss(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__mmask8_from(0b01010101), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]), create__m128_from([20.0f32, 19.0f32, 22.0f32, 17.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ss(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ss_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ss_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ss_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ss(
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__mmask8_from(0b01010101),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
            create__m128_from([120.0f32, 220.0f32, 320.0f32, 420.0f32]),
        ));
        check_float_array_equality(&result, &[10.954452, 210.0, 310.0, 410.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ss(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__mmask8_from(0b01010101), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]), create__m128_from([120.0f32, 220.0f32, 320.0f32, 420.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ss(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ss_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ss_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ss_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ss(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ss(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ss(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ss_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ss_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ss_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ss(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[1.8446743e19, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ss(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ss(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ss_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ss_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ss_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ss(
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ss(create__m128_from([0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ss(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ss_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ss_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ss_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ss(
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ss(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__mmask8_from(0b01010101), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ss(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ss_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ss_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ss_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ss(
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ss(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ss(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ss_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ss_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ss_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ss(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ss(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ss(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ss_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ss_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_ss_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_ss(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_ss(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_ss(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_ss_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_ss_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ss_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ss(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[2.236068, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ss(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ss(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ss() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ss_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ss_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ss(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        ));
        check_float_array_equality(&result, &[3.1622777, -1.0, 2.0, -3.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ss(create__mmask8_from(0b01010101), create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ss(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ss_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ss_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ss_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ss(
            create__mmask8_from(0b01010101),
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        ));
        check_float_array_equality(&result, &[10.488089, 200.0, 300.0, 400.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ss(create__mmask8_from(0b01010101), create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ss(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ss_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ss_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ss_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ss(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ss(create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ss(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ss_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ss_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ss_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ss(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[1.8446743e19, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ss(create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ss(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ss_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ss_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ss_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ss(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ss(create__mmask8_from(0b01010101), create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ss(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ss_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ss_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ss_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ss(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ss(create__mmask8_from(0b01010101), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ss(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ss_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ss_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ss_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ss(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ss(create__mmask8_from(0b01010101), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ss(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ss_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ss_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ss_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ss(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[1.8446743e19, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ss(create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ss(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ss_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ss_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_ss_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_ss(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_ss(create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_ss(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_ss_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_ss_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_sd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_sd(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([3.0, 4.0]),
            create__m128d_from([5.0, 6.0]),
        ));
        check_float_array_equality(&result, &[2.23606797749979, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_sd(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128d_from([3.0, 4.0]), create__m128d_from([5.0, 6.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_sd(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_sd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_sd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_sd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_sd(
            create__m128d_from([0.0f64, -1.0f64]),
            create__mmask8_from(0b01010101),
            create__m128d_from([10.0f64, 9.0f64]),
            create__m128d_from([20.0f64, 19.0f64]),
        ));
        check_float_array_equality(&result, &[4.47213595499958, 9.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_sd(create__m128d_from([0.0f64, -1.0f64]), create__mmask8_from(0b01010101), create__m128d_from([10.0f64, 9.0f64]), create__m128d_from([20.0f64, 19.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_sd(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_sd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_sd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_sd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_sd(
            create__m128d_from([100.0f64, 200.0f64]),
            create__mmask8_from(0b01010101),
            create__m128d_from([110.0f64, 210.0f64]),
            create__m128d_from([120.0f64, 220.0f64]),
        ));
        check_float_array_equality(&result, &[10.954451150103322, 210.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_sd(create__m128d_from([100.0f64, 200.0f64]), create__mmask8_from(0b01010101), create__m128d_from([110.0f64, 210.0f64]), create__m128d_from([120.0f64, 220.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_sd(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_sd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_sd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_sd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_sd(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_sd(create__m128d_from([f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_sd(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_sd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_sd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_sd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_sd(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.3407807929942596e154, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_sd(create__m128d_from([f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_sd(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_sd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_sd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_sd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_sd(
            create__m128d_from([0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0, 0.0]),
            create__m128d_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_sd(create__m128d_from([0.0, 0.0]), create__mmask8_from(0b01010101), create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_sd(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_sd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_sd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_sd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_sd(
            create__m128d_from([f64::NAN, f64::NAN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_sd(create__m128d_from([f64::NAN, f64::NAN]), create__mmask8_from(0b01010101), create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_sd(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_sd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_sd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_sd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_sd(
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_sd(create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__mmask8_from(0b01010101), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_sd(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_sd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_sd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_sd_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_sd(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([1.0, 2.0]),
        ));
        check_float_array_equality(&result, &[1.0, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_sd(create__m128d_from([f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_sd(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_sd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_sd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_sd_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_sd(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([1.0, 2.0]),
        ));
        check_float_array_equality(&result, &[1.0, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_sd(create__m128d_from([f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_sd(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_sd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_sd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_sd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_sd(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.7320508075688772, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_sd(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_sd(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_sd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_sd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_sd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_sd(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0f64, -1.0f64]),
            create__m128d_from([10.0f64, 9.0f64]),
        ));
        check_float_array_equality(&result, &[3.1622776601683795, -1.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_sd(create__mmask8_from(0b01010101), create__m128d_from([0.0f64, -1.0f64]), create__m128d_from([10.0f64, 9.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_sd(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_sd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_sd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_sd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_sd(
            create__mmask8_from(0b01010101),
            create__m128d_from([100.0f64, 200.0f64]),
            create__m128d_from([110.0f64, 210.0f64]),
        ));
        check_float_array_equality(&result, &[10.488088481701515, 200.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_sd(create__mmask8_from(0b01010101), create__m128d_from([100.0f64, 200.0f64]), create__m128d_from([110.0f64, 210.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_sd(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_sd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_sd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_sd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_sd(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_sd(create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_sd(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_sd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_sd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_sd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_sd(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.3407807929942596e154, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_sd(create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_sd(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_sd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_sd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_sd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_sd(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0, 0.0]),
            create__m128d_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_sd(create__mmask8_from(0b01010101), create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_sd(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_sd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_sd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_sd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_sd(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_sd(create__mmask8_from(0b01010101), create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_sd(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_sd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_sd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_sd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_sd(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_sd(create__mmask8_from(0b01010101), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_sd(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_sd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_sd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_sd_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_sd(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.3407807929942596e154, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_sd(create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_sd(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_sd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_sd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_sd_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_sd(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_sd(create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_sd(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_sd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_sd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_ss_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_sqrt_round_ss::<8>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[2.236068, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_ss::<8>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_ss::<8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_ss() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_ss_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_ss_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_sqrt_round_ss::<8>(
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        ));
        check_float_array_equality(&result, &[3.1622777, -1.0, 2.0, -3.0]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_ss::<8>(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_ss::<8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_ss_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_ss_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_ss_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_sqrt_round_ss::<8>(
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        ));
        check_float_array_equality(&result, &[10.488089, 200.0, 300.0, 400.0]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_ss::<8>(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_ss::<8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_ss_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_ss_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_ss_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_sqrt_round_ss::<8>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_ss::<8>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_ss::<8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_ss_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_ss_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_ss_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_sqrt_round_ss::<8>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[1.8446743e19, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_ss::<8>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_ss::<8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_ss_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_ss_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_ss_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_sqrt_round_ss::<8>(
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_ss::<8>(create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_ss::<8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_ss_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_ss_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_ss_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_sqrt_round_ss::<8>(
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_ss::<8>(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_ss::<8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_ss_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_ss_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_ss_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_sqrt_round_ss::<8>(
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_ss::<8>(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_ss::<8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_ss_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_ss_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_ss_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_sqrt_round_ss::<8>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[1.8446743e19, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_ss::<8>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_ss::<8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_ss_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_ss_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_ss_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_sqrt_round_ss::<8>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_ss::<8>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_ss::<8>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_ss_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_ss_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_ss_imm_4_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_sqrt_round_ss::<4>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[2.236068, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_ss::<4>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_ss::<4>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_ss_imm_4() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_ss_imm_4_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_ss_imm_11_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_sqrt_round_ss::<11>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[2.2360678, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_ss::<11>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_ss::<11>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_ss_imm_11() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_ss_imm_11_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_ss_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_round_ss::<8>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
            create__m128_from([9.0, 10.0, 11.0, 12.0]),
        ));
        check_float_array_equality(&result, &[3.0, 6.0, 7.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_ss::<8>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128_from([5.0, 6.0, 7.0, 8.0]), create__m128_from([9.0, 10.0, 11.0, 12.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_ss::<8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_ss() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_ss_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_ss_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_round_ss::<8>(
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__mmask8_from(0b01010101),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
            create__m128_from([20.0f32, 19.0f32, 22.0f32, 17.0f32]),
        ));
        check_float_array_equality(&result, &[4.472136, 9.0, 12.0, 7.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_ss::<8>(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__mmask8_from(0b01010101), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]), create__m128_from([20.0f32, 19.0f32, 22.0f32, 17.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_ss::<8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_ss_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_ss_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_ss_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_round_ss::<8>(
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__mmask8_from(0b01010101),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
            create__m128_from([120.0f32, 220.0f32, 320.0f32, 420.0f32]),
        ));
        check_float_array_equality(&result, &[10.954452, 210.0, 310.0, 410.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_ss::<8>(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__mmask8_from(0b01010101), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]), create__m128_from([120.0f32, 220.0f32, 320.0f32, 420.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_ss::<8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_ss_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_ss_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_ss_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_round_ss::<8>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_ss::<8>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_ss::<8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_ss_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_ss_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_ss_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_round_ss::<8>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[1.8446743e19, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_ss::<8>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_ss::<8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_ss_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_ss_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_ss_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_round_ss::<8>(
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_ss::<8>(create__m128_from([0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_ss::<8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_ss_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_ss_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_ss_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_round_ss::<8>(
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_ss::<8>(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__mmask8_from(0b01010101), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_ss::<8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_ss_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_ss_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_ss_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_round_ss::<8>(
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_ss::<8>(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_ss::<8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_ss_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_ss_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_ss_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_round_ss::<8>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_ss::<8>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_ss::<8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_ss_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_ss_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_ss_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_round_ss::<8>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.0, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_ss::<8>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_ss::<8>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_ss_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_ss_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_ss_imm_4_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_round_ss::<4>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
            create__m128_from([9.0, 10.0, 11.0, 12.0]),
        ));
        check_float_array_equality(&result, &[3.0, 6.0, 7.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_ss::<4>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128_from([5.0, 6.0, 7.0, 8.0]), create__m128_from([9.0, 10.0, 11.0, 12.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_ss::<4>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_ss_imm_4() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_ss_imm_4_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_ss_imm_11_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_sqrt_round_ss::<11>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
            create__m128_from([9.0, 10.0, 11.0, 12.0]),
        ));
        check_float_array_equality(&result, &[3.0, 6.0, 7.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_ss::<11>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128_from([5.0, 6.0, 7.0, 8.0]), create__m128_from([9.0, 10.0, 11.0, 12.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_ss::<11>(
                create_random__m128(),
                create_random__mmask8(),
                create_random__m128(),
                create_random__m128(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_ss_imm_11() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_ss_imm_11_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_ss_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_round_ss::<8>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[2.236068, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_ss::<8>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_round_ss::<8>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_ss() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_ss_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_ss_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_round_ss::<8>(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        ));
        check_float_array_equality(&result, &[3.1622777, -1.0, 2.0, -3.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_ss::<8>(create__mmask8_from(0b01010101), create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_round_ss::<8>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_ss_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_ss_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_ss_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_round_ss::<8>(
            create__mmask8_from(0b01010101),
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        ));
        check_float_array_equality(&result, &[10.488089, 200.0, 300.0, 400.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_ss::<8>(create__mmask8_from(0b01010101), create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_round_ss::<8>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_ss_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_ss_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_ss_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_round_ss::<8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_ss::<8>(create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_round_ss::<8>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_ss_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_ss_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_ss_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_round_ss::<8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[1.8446743e19, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_ss::<8>(create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_round_ss::<8>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_ss_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_ss_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_ss_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_round_ss::<8>(
            create__mmask8_from(0b01010101),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_ss::<8>(create__mmask8_from(0b01010101), create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_round_ss::<8>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_ss_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_ss_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_ss_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_round_ss::<8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_ss::<8>(create__mmask8_from(0b01010101), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_round_ss::<8>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_ss_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_ss_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_ss_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_round_ss::<8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_ss::<8>(create__mmask8_from(0b01010101), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_round_ss::<8>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_ss_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_ss_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_ss_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_round_ss::<8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[1.8446743e19, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_ss::<8>(create__mmask8_from(0b01010101), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_round_ss::<8>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_ss_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_ss_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_ss_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_round_ss::<8>(
            create__mmask8_from(0b01010101),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_ss::<8>(create__mmask8_from(0b01010101), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_round_ss::<8>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_ss_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_ss_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_ss_imm_4_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_round_ss::<4>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[2.236068, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_ss::<4>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_sqrt_round_ss::<4>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_ss_imm_4() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_ss_imm_4_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_ss_imm_11_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_sqrt_round_ss::<11>(
            create__mmask8_from(0b01010101),
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[2.2360678, 2.0, 3.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_ss::<11>(create__mmask8_from(0b01010101), create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_sqrt_round_ss::<11>(create_random__mmask8(), create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_ss_imm_11() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_ss_imm_11_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_sd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_sqrt_round_sd::<8>(
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.7320508075688772, 2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_sqrt_round_sd::<8>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_sd::<8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_sd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_sd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_sd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_sqrt_round_sd::<8>(
            create__m128d_from([0.0f64, -1.0f64]),
            create__m128d_from([10.0f64, 9.0f64]),
        ));
        check_float_array_equality(&result, &[3.1622776601683795, -1.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_sqrt_round_sd::<8>(create__m128d_from([0.0f64, -1.0f64]), create__m128d_from([10.0f64, 9.0f64]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_sd::<8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_sd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_sd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_sd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_sqrt_round_sd::<8>(
            create__m128d_from([100.0f64, 200.0f64]),
            create__m128d_from([110.0f64, 210.0f64]),
        ));
        check_float_array_equality(&result, &[10.488088481701515, 200.0]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_sd::<8>(create__m128d_from([100.0f64, 200.0f64]), create__m128d_from([110.0f64, 210.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_sd::<8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_sd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_sd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_sd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_sqrt_round_sd::<8>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_sd::<8>(create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_sd::<8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_sd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_sd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_sd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_sqrt_round_sd::<8>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.3407807929942596e154, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_sd::<8>(create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_sd::<8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_sd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_sd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_sd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_sqrt_round_sd::<8>(
            create__m128d_from([0.0, 0.0]),
            create__m128d_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_sqrt_round_sd::<8>(create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_sd::<8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_sd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_sd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_sd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_sqrt_round_sd::<8>(
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_sd::<8>(create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_sd::<8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_sd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_sd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_sd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_sqrt_round_sd::<8>(
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_sd::<8>(create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_sd::<8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_sd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_sd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_sd_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_sqrt_round_sd::<8>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.3407807929942596e154, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_sd::<8>(create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_sd::<8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_sd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_sd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_sd_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_sqrt_round_sd::<8>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_sqrt_round_sd::<8>(create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_sd::<8>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_sd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_sd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_sd_imm_4_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_sqrt_round_sd::<4>(
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.7320508075688772, 2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_sqrt_round_sd::<4>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_sd::<4>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_sd_imm_4() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_sd_imm_4_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_sqrt_round_sd_imm_11_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_sqrt_round_sd::<11>(
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.7320508075688772, 2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_sqrt_round_sd::<11>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sqrt_round_sd::<11>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_sqrt_round_sd_imm_11() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_sqrt_round_sd_imm_11_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_sd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_round_sd::<8>(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([3.0, 4.0]),
            create__m128d_from([5.0, 6.0]),
        ));
        check_float_array_equality(&result, &[2.23606797749979, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_sd::<8>(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128d_from([3.0, 4.0]), create__m128d_from([5.0, 6.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_sd::<8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_sd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_sd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_sd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_round_sd::<8>(
            create__m128d_from([0.0f64, -1.0f64]),
            create__mmask8_from(0b01010101),
            create__m128d_from([10.0f64, 9.0f64]),
            create__m128d_from([20.0f64, 19.0f64]),
        ));
        check_float_array_equality(&result, &[4.47213595499958, 9.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_sd::<8>(create__m128d_from([0.0f64, -1.0f64]), create__mmask8_from(0b01010101), create__m128d_from([10.0f64, 9.0f64]), create__m128d_from([20.0f64, 19.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_sd::<8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_sd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_sd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_sd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_round_sd::<8>(
            create__m128d_from([100.0f64, 200.0f64]),
            create__mmask8_from(0b01010101),
            create__m128d_from([110.0f64, 210.0f64]),
            create__m128d_from([120.0f64, 220.0f64]),
        ));
        check_float_array_equality(&result, &[10.954451150103322, 210.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_sd::<8>(create__m128d_from([100.0f64, 200.0f64]), create__mmask8_from(0b01010101), create__m128d_from([110.0f64, 210.0f64]), create__m128d_from([120.0f64, 220.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_sd::<8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_sd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_sd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_sd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_round_sd::<8>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_sd::<8>(create__m128d_from([f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_sd::<8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_sd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_sd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_sd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_round_sd::<8>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.3407807929942596e154, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_sd::<8>(create__m128d_from([f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_sd::<8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_sd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_sd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_sd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_round_sd::<8>(
            create__m128d_from([0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0, 0.0]),
            create__m128d_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_sd::<8>(create__m128d_from([0.0, 0.0]), create__mmask8_from(0b01010101), create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_sd::<8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_sd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_sd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_sd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_round_sd::<8>(
            create__m128d_from([f64::NAN, f64::NAN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_sd::<8>(create__m128d_from([f64::NAN, f64::NAN]), create__mmask8_from(0b01010101), create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_sd::<8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_sd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_sd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_sd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_round_sd::<8>(
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_sd::<8>(create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__mmask8_from(0b01010101), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_sd::<8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_sd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_sd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_sd_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_round_sd::<8>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([1.0, 2.0]),
        ));
        check_float_array_equality(&result, &[1.0, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_sd::<8>(create__m128d_from([f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_sd::<8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_sd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_sd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_sd_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_round_sd::<8>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([1.0, 2.0]),
        ));
        check_float_array_equality(&result, &[1.0, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_sd::<8>(create__m128d_from([f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_sd::<8>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_sd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_sd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_sd_imm_4_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_round_sd::<4>(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([3.0, 4.0]),
            create__m128d_from([5.0, 6.0]),
        ));
        check_float_array_equality(&result, &[2.23606797749979, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_sd::<4>(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128d_from([3.0, 4.0]), create__m128d_from([5.0, 6.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_sd::<4>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_sd_imm_4() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_sd_imm_4_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_sqrt_round_sd_imm_11_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_sqrt_round_sd::<11>(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128d_from([3.0, 4.0]),
            create__m128d_from([5.0, 6.0]),
        ));
        check_float_array_equality(&result, &[2.2360679774997894, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_sqrt_round_sd::<11>(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128d_from([3.0, 4.0]), create__m128d_from([5.0, 6.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_sqrt_round_sd::<11>(
                create_random__m128d(),
                create_random__mmask8(),
                create_random__m128d(),
                create_random__m128d(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_sqrt_round_sd_imm_11() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_sqrt_round_sd_imm_11_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_sd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_round_sd::<8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.7320508075688772, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_sd::<8>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_sqrt_round_sd::<8>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_sd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_sd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_sd_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_round_sd::<8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0f64, -1.0f64]),
            create__m128d_from([10.0f64, 9.0f64]),
        ));
        check_float_array_equality(&result, &[3.1622776601683795, -1.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_sd::<8>(create__mmask8_from(0b01010101), create__m128d_from([0.0f64, -1.0f64]), create__m128d_from([10.0f64, 9.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_sqrt_round_sd::<8>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_sd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_sd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_sd_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_round_sd::<8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([100.0f64, 200.0f64]),
            create__m128d_from([110.0f64, 210.0f64]),
        ));
        check_float_array_equality(&result, &[10.488088481701515, 200.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_sd::<8>(create__mmask8_from(0b01010101), create__m128d_from([100.0f64, 200.0f64]), create__m128d_from([110.0f64, 210.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_sqrt_round_sd::<8>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_sd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_sd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_sd_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_round_sd::<8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_sd::<8>(create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_sqrt_round_sd::<8>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_sd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_sd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_sd_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_round_sd::<8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.3407807929942596e154, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_sd::<8>(create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_sqrt_round_sd::<8>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_sd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_sd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_sd_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_round_sd::<8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([0.0, 0.0]),
            create__m128d_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_sd::<8>(create__mmask8_from(0b01010101), create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_sqrt_round_sd::<8>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_sd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_sd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_sd_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_round_sd::<8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_sd::<8>(create__mmask8_from(0b01010101), create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_sqrt_round_sd::<8>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_sd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_sd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_sd_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_round_sd::<8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_sd::<8>(create__mmask8_from(0b01010101), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_sqrt_round_sd::<8>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_sd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_sd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_sd_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_round_sd::<8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.3407807929942596e154, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_sd::<8>(create__mmask8_from(0b01010101), create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_sqrt_round_sd::<8>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_sd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_sd_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_sd_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_round_sd::<8>(
            create__mmask8_from(0b01010101),
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_sd::<8>(create__mmask8_from(0b01010101), create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_sqrt_round_sd::<8>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_sd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_sd_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_sd_imm_4_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_round_sd::<4>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.7320508075688772, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_sd::<4>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_sqrt_round_sd::<4>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_sd_imm_4() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_sd_imm_4_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_sqrt_round_sd_imm_11_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_sqrt_round_sd::<11>(
            create__mmask8_from(0b01010101),
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[1.7320508075688772, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_sqrt_round_sd::<11>(create__mmask8_from(0b01010101), create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm_maskz_sqrt_round_sd::<11>(create_random__mmask8(), create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_sqrt_round_sd_imm_11() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_sqrt_round_sd_imm_11_impl() }
}
