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

#[target_feature(enable = "avx")]
fn test_x86_avx_mm256_rsqrt_ps_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_rsqrt_ps(create__m256_from([
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
        ])));
        check_float_array_equality(
            &result,
            &[
                0.9998779, 0.70703125, 0.5772705, 0.49993896, 0.44714355, 0.40826416, 0.3779297, 0.35351563,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_rsqrt_ps(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_rsqrt_ps(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx_mm256_rsqrt_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx_mm256_rsqrt_ps_impl() }
}

#[target_feature(enable = "avx")]
fn test_x86_avx_mm256_rsqrt_ps_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_rsqrt_ps(create__m256_from([
            0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32,
        ])));
        check_float_array_equality(&result, &[f32::INFINITY, f32::NAN, 0.70703125, f32::NAN, 0.49993896, f32::NAN, 0.40826416, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm256_rsqrt_ps(create__m256_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_rsqrt_ps(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx_mm256_rsqrt_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx_mm256_rsqrt_ps_normal2_impl() }
}

#[target_feature(enable = "avx")]
fn test_x86_avx_mm256_rsqrt_ps_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_rsqrt_ps(create__m256_from([
            100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32,
        ])));
        check_float_array_equality(&result, &[0.099990845, 0.07070923, 0.05773163, 0.049995422, 0.04471588, 0.04082489, 0.03779602, 0.035354614]).map_err(|e| crate::cpu::with_call(e, "_mm256_rsqrt_ps(create__m256_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_rsqrt_ps(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx_mm256_rsqrt_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx_mm256_rsqrt_ps_normal3_impl() }
}

#[target_feature(enable = "avx")]
fn test_x86_avx_mm256_rsqrt_ps_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_rsqrt_ps(create__m256_from([
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
        ])));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm256_rsqrt_ps(create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_rsqrt_ps(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx_mm256_rsqrt_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx_mm256_rsqrt_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx")]
fn test_x86_avx_mm256_rsqrt_ps_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_rsqrt_ps(create__m256_from([
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
        ])));
        check_float_array_equality(&result, &[5.421011e-20, 5.421011e-20, 5.421011e-20, 5.421011e-20, 5.421011e-20, 5.421011e-20, 5.421011e-20, 5.421011e-20]).map_err(|e| crate::cpu::with_call(e, "_mm256_rsqrt_ps(create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_rsqrt_ps(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx_mm256_rsqrt_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx_mm256_rsqrt_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx")]
fn test_x86_avx_mm256_rsqrt_ps_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_rsqrt_ps(create__m256_from([
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ])));
        check_float_array_equality(
            &result,
            &[
                f32::INFINITY,
                f32::INFINITY,
                f32::INFINITY,
                f32::INFINITY,
                f32::INFINITY,
                f32::INFINITY,
                f32::INFINITY,
                f32::INFINITY,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_rsqrt_ps(create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_rsqrt_ps(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx_mm256_rsqrt_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx_mm256_rsqrt_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx")]
fn test_x86_avx_mm256_rsqrt_ps_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_rsqrt_ps(create__m256_from([
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
        ])));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm256_rsqrt_ps(create__m256_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_rsqrt_ps(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx_mm256_rsqrt_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx_mm256_rsqrt_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx")]
fn test_x86_avx_mm256_rsqrt_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_rsqrt_ps(create__m256_from([
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::MIN_POSITIVE / 2.0,
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::MIN_POSITIVE / 2.0,
        ])));
        check_float_array_equality(&result, &[0.0, f32::NAN, -f32::INFINITY, f32::INFINITY, 0.0, f32::NAN, -f32::INFINITY, f32::INFINITY]).map_err(|e| crate::cpu::with_call(e, "_mm256_rsqrt_ps(create__m256_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_rsqrt_ps(create_random__m256());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx_mm256_rsqrt_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx_mm256_rsqrt_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx,sse")]
fn test_x86_avx_mm256_rsqrt_ps_vs_narrow_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("sse")) {
        return Ok(Verdict::Skipped("sse not present"));
    }
    unsafe {
        let a_wide = create__m256_from([1.0f32, 2.0f32, 3.0f32, 4.0f32, 5.0f32, 6.0f32, 7.0f32, 8.0f32]);
        let a_narrow = create__m128_from([1.0f32, 2.0f32, 3.0f32, 4.0f32]);
        let wide = unpack__m256_to_f32_array(_mm256_rsqrt_ps(a_wide));
        let narrow = unpack__m128_to_f32_array(_mm_rsqrt_ps(a_narrow));
        check_float_array_equality(&wide[..4], &narrow)
            .map_err(|e| crate::cpu::with_call(e, "_mm256_rsqrt_ps(a_wide) vs _mm_rsqrt_ps(a_narrow)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx_mm256_rsqrt_ps_vs_narrow() -> Result<Verdict, String> {
    unsafe { test_x86_avx_mm256_rsqrt_ps_vs_narrow_impl() }
}
