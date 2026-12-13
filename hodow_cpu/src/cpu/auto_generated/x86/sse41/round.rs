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

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_pd_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_pd::<0>(create__m128d_from([1.0, 2.0])));
        check_float_array_equality(&result, &[1.0, 2.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_round_pd::<0>(create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_pd::<0>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_pd() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_pd_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_pd_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_pd::<0>(create__m128d_from([0.0f64, -1.0f64])));
        check_float_array_equality(&result, &[0.0, -1.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_round_pd::<0>(create__m128d_from([0.0f64, -1.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_pd::<0>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_pd_normal2_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_pd_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_pd::<0>(create__m128d_from([100.0f64, 200.0f64])));
        check_float_array_equality(&result, &[100.0, 200.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_round_pd::<0>(create__m128d_from([100.0f64, 200.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_pd::<0>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_pd_normal3_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_pd_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_pd::<0>(create__m128d_from([f64::MIN, f64::MIN])));
        check_float_array_equality(&result, &[-1.7976931348623157e308, -1.7976931348623157e308])
            .map_err(|e| crate::cpu::with_call(e, "_mm_round_pd::<0>(create__m128d_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_pd::<0>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_pd_boundary_min_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_pd_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_pd::<0>(create__m128d_from([f64::MAX, f64::MAX])));
        check_float_array_equality(&result, &[1.7976931348623157e308, 1.7976931348623157e308])
            .map_err(|e| crate::cpu::with_call(e, "_mm_round_pd::<0>(create__m128d_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_pd::<0>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_pd_boundary_max_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_pd_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_pd::<0>(create__m128d_from([0.0, 0.0])));
        check_float_array_equality(&result, &[0.0, 0.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_round_pd::<0>(create__m128d_from([0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_pd::<0>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_pd_boundary_zero_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_pd_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_pd::<0>(create__m128d_from([f64::NAN, f64::NAN])));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN])
            .map_err(|e| crate::cpu::with_call(e, "_mm_round_pd::<0>(create__m128d_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_pd::<0>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_pd_boundary_allones_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_pd::<0>(create__m128d_from([
            f64::INFINITY,
            f64::NEG_INFINITY,
        ])));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_pd::<0>(create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_pd::<0>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_pd_imm_1_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_pd::<1>(create__m128d_from([1.0, 2.0])));
        check_float_array_equality(&result, &[1.0, 2.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_round_pd::<1>(create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_pd::<1>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_pd_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_pd_imm_1_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_pd_imm_15_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_pd::<15>(create__m128d_from([1.0, 2.0])));
        check_float_array_equality(&result, &[1.0, 2.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_round_pd::<15>(create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_pd::<15>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_pd_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_pd_imm_15_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_pd_imm_7_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_pd::<7>(create__m128d_from([1.0, 2.0])));
        check_float_array_equality(&result, &[1.0, 2.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_round_pd::<7>(create__m128d_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_pd::<7>(create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_pd_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_pd_imm_7_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ps_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ps::<0>(create__m128_from([1.0, 2.0, 3.0, 4.0])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_round_ps::<0>(create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ps::<0>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ps() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ps_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ps_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result =
            unpack__m128_to_f32_array(_mm_round_ps::<0>(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32])));
        check_float_array_equality(&result, &[0.0, -1.0, 2.0, -3.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_ps::<0>(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ps::<0>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ps_normal2_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ps_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ps::<0>(create__m128_from([
            100.0f32, 200.0f32, 300.0f32, 400.0f32,
        ])));
        check_float_array_equality(&result, &[100.0, 200.0, 300.0, 400.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_ps::<0>(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ps::<0>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ps_normal3_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ps_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ps::<0>(create__m128_from([
            f32::MIN,
            f32::MIN,
            f32::MIN,
            f32::MIN,
        ])));
        check_float_array_equality(&result, &[-3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(
            |e| {
                crate::cpu::with_call(
                    e,
                    "_mm_round_ps::<0>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))",
                )
            },
        )?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ps::<0>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ps_boundary_min_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ps_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ps::<0>(create__m128_from([
            f32::MAX,
            f32::MAX,
            f32::MAX,
            f32::MAX,
        ])));
        check_float_array_equality(&result, &[3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(
            |e| {
                crate::cpu::with_call(
                    e,
                    "_mm_round_ps::<0>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))",
                )
            },
        )?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ps::<0>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ps_boundary_max_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ps_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ps::<0>(create__m128_from([0.0, 0.0, 0.0, 0.0])));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_round_ps::<0>(create__m128_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ps::<0>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ps_boundary_zero_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ps_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ps::<0>(create__m128_from([
            f32::NAN,
            f32::NAN,
            f32::NAN,
            f32::NAN,
        ])));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_ps::<0>(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ps::<0>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ps_boundary_allones_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ps::<0>(create__m128_from([
            f32::INFINITY,
            f32::NEG_INFINITY,
            -0.0,
            f32::MIN_POSITIVE / 2.0,
        ])));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_round_ps::<0>(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ps::<0>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ps_imm_1_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ps::<1>(create__m128_from([1.0, 2.0, 3.0, 4.0])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_round_ps::<1>(create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ps::<1>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ps_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ps_imm_1_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ps_imm_15_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ps::<15>(create__m128_from([1.0, 2.0, 3.0, 4.0])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_round_ps::<15>(create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ps::<15>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ps_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ps_imm_15_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ps_imm_7_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ps::<7>(create__m128_from([1.0, 2.0, 3.0, 4.0])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_round_ps::<7>(create__m128_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ps::<7>(create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ps_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ps_imm_7_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_sd_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_sd::<0>(
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_sd::<0>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_sd() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_sd_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_sd_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_sd::<0>(
            create__m128d_from([0.0f64, -1.0f64]),
            create__m128d_from([10.0f64, 9.0f64]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_sd::<0>(create__m128d_from([0.0f64, -1.0f64]), create__m128d_from([10.0f64, 9.0f64]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_sd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_sd_normal2_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_sd_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_sd::<0>(
            create__m128d_from([100.0f64, 200.0f64]),
            create__m128d_from([110.0f64, 210.0f64]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_sd::<0>(create__m128d_from([100.0f64, 200.0f64]), create__m128d_from([110.0f64, 210.0f64]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_sd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_sd_normal3_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_sd_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_sd::<0>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_sd::<0>(create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MIN, f64::MIN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_sd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_sd_boundary_min_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_sd_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_sd::<0>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_sd::<0>(create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MAX, f64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_sd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_sd_boundary_max_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_sd_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_sd::<0>(
            create__m128d_from([0.0, 0.0]),
            create__m128d_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_sd::<0>(create__m128d_from([0.0, 0.0]), create__m128d_from([0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_sd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_sd_boundary_zero_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_sd_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_sd::<0>(
            create__m128d_from([f64::NAN, f64::NAN]),
            create__m128d_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_sd::<0>(create__m128d_from([f64::NAN, f64::NAN]), create__m128d_from([f64::NAN, f64::NAN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_sd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_sd_boundary_allones_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_sd_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_sd::<0>(
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "_mm_round_sd::<0>(create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_sd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_sd_boundary_mixed_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_sd_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_sd::<0>(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__m128d_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[1.7976931348623157e308, -1.7976931348623157e308]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_sd::<0>(create__m128d_from([f64::MIN, f64::MIN]), create__m128d_from([f64::MAX, f64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_sd_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_sd_asym_min_max_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_sd_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_sd::<0>(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__m128d_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-1.7976931348623157e308, 1.7976931348623157e308]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_sd::<0>(create__m128d_from([f64::MAX, f64::MAX]), create__m128d_from([f64::MIN, f64::MIN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_sd::<0>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_sd_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_sd_asym_max_min_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_sd_imm_1_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_sd::<1>(
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_sd::<1>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_sd::<1>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_sd_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_sd_imm_1_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_sd_imm_15_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_sd::<15>(
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_sd::<15>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_sd::<15>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_sd_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_sd_imm_15_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_sd_imm_7_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_round_sd::<7>(
            create__m128d_from([1.0, 2.0]),
            create__m128d_from([3.0, 4.0]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_sd::<7>(create__m128d_from([1.0, 2.0]), create__m128d_from([3.0, 4.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_sd::<7>(create_random__m128d(), create_random__m128d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_sd_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_sd_imm_7_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ss_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ss::<0>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 3.0, 4.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_ss::<0>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ss() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ss_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ss_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ss::<0>(
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        ));
        check_float_array_equality(&result, &[10.0, -1.0, 2.0, -3.0]).map_err(|e| crate::cpu::with_call(e, "_mm_round_ss::<0>(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__m128_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ss_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ss_normal2_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ss_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ss::<0>(
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        ));
        check_float_array_equality(&result, &[110.0, 200.0, 300.0, 400.0]).map_err(|e| crate::cpu::with_call(e, "_mm_round_ss::<0>(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__m128_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ss_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ss_normal3_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ss_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ss::<0>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_round_ss::<0>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ss_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ss_boundary_min_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ss_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ss::<0>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_round_ss::<0>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ss_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ss_boundary_max_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ss_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ss::<0>(
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_ss::<0>(create__m128_from([0.0, 0.0, 0.0, 0.0]), create__m128_from([0.0, 0.0, 0.0, 0.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ss_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ss_boundary_zero_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ss_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ss::<0>(
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_round_ss::<0>(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ss_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ss_boundary_allones_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ss_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ss::<0>(
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm_round_ss::<0>(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ss_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ss_boundary_mixed_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ss_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ss::<0>(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[3.4028235e38, -3.4028235e38, -3.4028235e38, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_round_ss::<0>(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ss_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ss_asym_min_max_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ss_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ss::<0>(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[-3.4028235e38, 3.4028235e38, 3.4028235e38, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_round_ss::<0>(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ss::<0>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ss_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ss_asym_max_min_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ss_imm_1_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ss::<1>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 3.0, 4.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_ss::<1>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ss::<1>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ss_imm_1() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ss_imm_1_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ss_imm_15_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ss::<15>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 3.0, 4.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_ss::<15>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ss::<15>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ss_imm_15() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ss_imm_15_impl() }
}

#[target_feature(enable = "sse4.1")]
fn test_x86_sse41_mm_round_ss_imm_7_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_round_ss::<7>(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__m128_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 3.0, 4.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_round_ss::<7>(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__m128_from([5.0, 6.0, 7.0, 8.0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_round_ss::<7>(create_random__m128(), create_random__m128());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_sse41_mm_round_ss_imm_7() -> Result<Verdict, String> {
    unsafe { test_x86_sse41_mm_round_ss_imm_7_impl() }
}
