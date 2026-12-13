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

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi8_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_sign_epi8(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_sign_epi8(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi8(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi8() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi8_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi8_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_sign_epi8(
            create__m128i_from_i8_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
            create__m128i_from_i8_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]),
        ));
        check_array_equality(&result, &[0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi8(create__m128i_from_i8_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]), create__m128i_from_i8_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi8(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi8_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi8_normal2_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi8_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_sign_epi8(
            create__m128i_from_i8_array([
                100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64,
            ]),
            create__m128i_from_i8_array([
                110, -46, 54, -102, -2, 98, -58, 42, -114, -14, 86, -70, 30, -126, -26, 74,
            ]),
        ));
        check_array_equality(&result, &[100, 56, 44, 112, 12, 88, 68, 32, 124, 24, 76, 80, 20, -120, 36, 64]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi8(create__m128i_from_i8_array([100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64]), create__m128i_from_i8_array([110, -46, 54, -102, -2, 98, -58, 42, -114, -14, 86, -70, 30, -126, -26, 74]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi8(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi8_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi8_normal3_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi8_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_sign_epi8(
            create__m128i_from_i8_array([
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
            ]),
            create__m128i_from_i8_array([
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
            ]),
        ));
        check_array_equality(&result, &[-128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi8(create__m128i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]), create__m128i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi8(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi8_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi8_boundary_min_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi8_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_sign_epi8(
            create__m128i_from_i8_array([
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
            ]),
            create__m128i_from_i8_array([
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
            ]),
        ));
        check_array_equality(&result, &[127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi8(create__m128i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]), create__m128i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi8(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi8_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi8_boundary_max_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi8_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_sign_epi8(
            create__m128i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create__m128i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi8(create__m128i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create__m128i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi8(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi8_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi8_boundary_zero_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi8_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_sign_epi8(
            create__m128i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
            create__m128i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi8(create__m128i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]), create__m128i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi8(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi8_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi8_boundary_allones_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi8_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_sign_epi8(
            create__m128i_from_i8_array([
                i8::MIN,
                i8::MAX,
                0,
                -1,
                i8::MIN,
                i8::MAX,
                0,
                -1,
                i8::MIN,
                i8::MAX,
                0,
                -1,
                i8::MIN,
                i8::MAX,
                0,
                -1,
            ]),
            create__m128i_from_i8_array([
                i8::MIN,
                i8::MAX,
                0,
                -1,
                i8::MIN,
                i8::MAX,
                0,
                -1,
                i8::MIN,
                i8::MAX,
                0,
                -1,
                i8::MIN,
                i8::MAX,
                0,
                -1,
            ]),
        ));
        check_array_equality(&result, &[-128, 127, 0, 1, -128, 127, 0, 1, -128, 127, 0, 1, -128, 127, 0, 1]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi8(create__m128i_from_i8_array([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]), create__m128i_from_i8_array([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi8(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi8_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi8_boundary_mixed_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi8_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_sign_epi8(
            create__m128i_from_i8_array([
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
            ]),
            create__m128i_from_i8_array([
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
            ]),
        ));
        check_array_equality(&result, &[-128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi8(create__m128i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]), create__m128i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi8(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi8_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi8_asym_min_max_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi8_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_sign_epi8(
            create__m128i_from_i8_array([
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
            ]),
            create__m128i_from_i8_array([
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
            ]),
        ));
        check_array_equality(&result, &[-127, -127, -127, -127, -127, -127, -127, -127, -127, -127, -127, -127, -127, -127, -127, -127]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi8(create__m128i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]), create__m128i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi8(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi8_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi8_asym_max_min_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi16_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_sign_epi16(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[1, 0, 2, 0, 3, 0, 4, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi16(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi16(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi16() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi16_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi16_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_sign_epi16(
            create__m128i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7]),
            create__m128i_from_i16_array([10, 9, 12, 7, 14, 5, 16, 3]),
        ));
        check_array_equality(&result, &[0, -1, 2, -3, 4, -5, 6, -7]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi16(create__m128i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7]), create__m128i_from_i16_array([10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi16(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi16_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi16_normal2_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi16_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_sign_epi16(
            create__m128i_from_i16_array([100, 200, 300, 400, 500, 600, 700, 800]),
            create__m128i_from_i16_array([110, 210, 310, 410, 510, 610, 710, 810]),
        ));
        check_array_equality(&result, &[100, 200, 300, 400, 500, 600, 700, 800]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi16(create__m128i_from_i16_array([100, 200, 300, 400, 500, 600, 700, 800]), create__m128i_from_i16_array([110, 210, 310, 410, 510, 610, 710, 810]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi16(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi16_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi16_normal3_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi16_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_sign_epi16(
            create__m128i_from_i16_array([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
            ]),
            create__m128i_from_i16_array([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
            ]),
        ));
        check_array_equality(&result, &[-32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi16(create__m128i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create__m128i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi16(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi16_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi16_boundary_min_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi16_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_sign_epi16(
            create__m128i_from_i16_array([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
            ]),
            create__m128i_from_i16_array([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
            ]),
        ));
        check_array_equality(&result, &[32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi16(create__m128i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create__m128i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi16(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi16_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi16_boundary_max_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi16_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_sign_epi16(
            create__m128i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0]),
            create__m128i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi16(create__m128i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0]), create__m128i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi16(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi16_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi16_boundary_zero_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi16_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_sign_epi16(
            create__m128i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1]),
            create__m128i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[1, 1, 1, 1, 1, 1, 1, 1]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi16(create__m128i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1]), create__m128i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi16(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi16_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi16_boundary_allones_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi16_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_sign_epi16(
            create__m128i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]),
            create__m128i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]),
        ));
        check_array_equality(&result, &[-32768, 32767, 0, 1, -32768, 32767, 0, 1]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi16(create__m128i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]), create__m128i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi16(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi16_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi16_boundary_mixed_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi16_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_sign_epi16(
            create__m128i_from_i16_array([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
            ]),
            create__m128i_from_i16_array([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
            ]),
        ));
        check_array_equality(&result, &[-32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi16(create__m128i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create__m128i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi16(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi16_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi16_asym_min_max_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi16_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_sign_epi16(
            create__m128i_from_i16_array([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
            ]),
            create__m128i_from_i16_array([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
            ]),
        ));
        check_array_equality(&result, &[-32767, -32767, -32767, -32767, -32767, -32767, -32767, -32767]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi16(create__m128i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create__m128i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi16(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi16_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi16_asym_max_min_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi32_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i32_array(_mm_sign_epi32(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[1, 2, 3, 4]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi32(create__m128i_from_i32_array([1, 2, 3, 4]), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi32(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi32() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi32_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi32_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i32_array(_mm_sign_epi32(
            create__m128i_from_i32_array([0, -1, 2, -3]),
            create__m128i_from_i32_array([10, 9, 12, 7]),
        ));
        check_array_equality(&result, &[0, -1, 2, -3]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi32(create__m128i_from_i32_array([0, -1, 2, -3]), create__m128i_from_i32_array([10, 9, 12, 7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi32(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi32_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi32_normal2_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi32_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i32_array(_mm_sign_epi32(
            create__m128i_from_i32_array([100, 200, 300, 400]),
            create__m128i_from_i32_array([110, 210, 310, 410]),
        ));
        check_array_equality(&result, &[100, 200, 300, 400]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi32(create__m128i_from_i32_array([100, 200, 300, 400]), create__m128i_from_i32_array([110, 210, 310, 410]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi32(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi32_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi32_normal3_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi32_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i32_array(_mm_sign_epi32(
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        ));
        check_array_equality(&result, &[-2147483648, -2147483648, -2147483648, -2147483648]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi32(create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi32(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi32_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi32_boundary_min_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi32_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i32_array(_mm_sign_epi32(
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        ));
        check_array_equality(&result, &[2147483647, 2147483647, 2147483647, 2147483647]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi32(create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi32(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi32_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi32_boundary_max_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi32_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i32_array(_mm_sign_epi32(
            create__m128i_from_i32_array([0, 0, 0, 0]),
            create__m128i_from_i32_array([0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi32(create__m128i_from_i32_array([0, 0, 0, 0]), create__m128i_from_i32_array([0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi32(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi32_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi32_boundary_zero_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi32_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i32_array(_mm_sign_epi32(
            create__m128i_from_i32_array([-1, -1, -1, -1]),
            create__m128i_from_i32_array([-1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[1, 1, 1, 1]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi32(create__m128i_from_i32_array([-1, -1, -1, -1]), create__m128i_from_i32_array([-1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi32(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi32_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi32_boundary_allones_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi32_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i32_array(_mm_sign_epi32(
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
            create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]),
        ));
        check_array_equality(&result, &[-2147483648, 2147483647, 0, 1]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi32(create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]), create__m128i_from_i32_array([i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi32(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi32_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi32_boundary_mixed_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi32_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i32_array(_mm_sign_epi32(
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        ));
        check_array_equality(&result, &[-2147483648, -2147483648, -2147483648, -2147483648]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi32(create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi32(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi32_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi32_asym_min_max_impl() }
}

#[target_feature(enable = "ssse3")]
fn test_x86_ssse3_mm_sign_epi32_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i32_array(_mm_sign_epi32(
            create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        ));
        check_array_equality(&result, &[-2147483647, -2147483647, -2147483647, -2147483647]).map_err(|e| crate::cpu::with_call(e, "_mm_sign_epi32(create__m128i_from_i32_array([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create__m128i_from_i32_array([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_sign_epi32(create_random__m128i(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_ssse3_mm_sign_epi32_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_ssse3_mm_sign_epi32_asym_max_min_impl() }
}
