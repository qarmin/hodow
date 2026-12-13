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
fn test_x86_avx512f_mm512_cvtepi32_epi64_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_cvtepi32_epi64(create__m256i_from_i32_array([
            1, 2, 3, 4, 5, 6, 7, 8,
        ])));
        check_array_equality(&result, &[1, 2, 3, 4, 5, 6, 7, 8]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_cvtepi32_epi64(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi64(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi64() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi64_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi64_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_cvtepi32_epi64(create__m256i_from([0, -1, 2, -3])));
        check_array_equality(&result, &[0, 0, -1, -1, 2, 0, -3, -1])
            .map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi64(create__m256i_from([0, -1, 2, -3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi64(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi64_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi64_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi64_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_cvtepi32_epi64(create__m256i_from([100, 200, 300, 400])));
        check_array_equality(&result, &[100, 0, 200, 0, 300, 0, 400, 0])
            .map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi64(create__m256i_from([100, 200, 300, 400]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi64(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi64_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi64_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi64_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_cvtepi32_epi64(create__m256i_from([
            i64::MIN,
            i64::MIN,
            i64::MIN,
            i64::MIN,
        ])));
        check_array_equality(
            &result,
            &[0, -2147483648, 0, -2147483648, 0, -2147483648, 0, -2147483648],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_cvtepi32_epi64(create__m256i_from([i64::MIN, i64::MIN, i64::MIN, i64::MIN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi64(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi64_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi64_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi64_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_cvtepi32_epi64(create__m256i_from([
            i64::MAX,
            i64::MAX,
            i64::MAX,
            i64::MAX,
        ])));
        check_array_equality(
            &result,
            &[-1, 2147483647, -1, 2147483647, -1, 2147483647, -1, 2147483647],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_cvtepi32_epi64(create__m256i_from([i64::MAX, i64::MAX, i64::MAX, i64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi64(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi64_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi64_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi64_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_cvtepi32_epi64(create__m256i_from([0, 0, 0, 0])));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0])
            .map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi64(create__m256i_from([0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi64(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi64_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi64_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi64_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_cvtepi32_epi64(create__m256i_from([-1, -1, -1, -1])));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1])
            .map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi64(create__m256i_from([-1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi64(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi64_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi64_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi64_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_cvtepi32_epi64(create__m256i_from([i64::MIN, i64::MAX, 0, -1])));
        check_array_equality(&result, &[0, -2147483648, -1, 2147483647, 0, 0, -1, -1]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_cvtepi32_epi64(create__m256i_from([i64::MIN, i64::MAX, 0, -1]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi64(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi64_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi64_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_mask_cvtepi32_epi64(
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24]),
        ));
        check_array_equality(&result, &[17, 17179869187, 19, 34359738375, 21, 51539607563, 23, 68719476751]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi64(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi64(create_random__m512i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi64() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi64_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_mask_cvtepi32_epi64(
            create__m512i_from([0, -1, 2, -3, 4, -5, 6, -7]),
            create__mmask8_from(0b01010101),
            create__m256i_from([10, 9, 12, 7]),
        ));
        check_array_equality(&result, &[10, -1, 9, -3, 12, -5, 7, -7]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi64(create__m512i_from([0, -1, 2, -3, 4, -5, 6, -7]), create__mmask8_from(0b01010101), create__m256i_from([10, 9, 12, 7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi64(create_random__m512i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi64_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_mask_cvtepi32_epi64(
            create__m512i_from([100, 200, 300, 400, 500, 600, 700, 800]),
            create__mmask8_from(0b01010101),
            create__m256i_from([110, 210, 310, 410]),
        ));
        check_array_equality(&result, &[110, 200, 210, 400, 310, 600, 410, 800]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi64(create__m512i_from([100, 200, 300, 400, 500, 600, 700, 800]), create__mmask8_from(0b01010101), create__m256i_from([110, 210, 310, 410]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi64(create_random__m512i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi64_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_mask_cvtepi32_epi64(
            create__m512i_from([
                i64::MIN,
                i64::MIN,
                i64::MIN,
                i64::MIN,
                i64::MIN,
                i64::MIN,
                i64::MIN,
                i64::MIN,
            ]),
            create__mmask8_from(0b01010101),
            create__m256i_from([i64::MIN, i64::MIN, i64::MIN, i64::MIN]),
        ));
        check_array_equality(&result, &[0, -9223372036854775808, 0, -9223372036854775808, 0, -9223372036854775808, 0, -9223372036854775808]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi64(create__m512i_from([i64::MIN, i64::MIN, i64::MIN, i64::MIN, i64::MIN, i64::MIN, i64::MIN, i64::MIN]), create__mmask8_from(0b01010101), create__m256i_from([i64::MIN, i64::MIN, i64::MIN, i64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi64(create_random__m512i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi64_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_mask_cvtepi32_epi64(
            create__m512i_from([
                i64::MAX,
                i64::MAX,
                i64::MAX,
                i64::MAX,
                i64::MAX,
                i64::MAX,
                i64::MAX,
                i64::MAX,
            ]),
            create__mmask8_from(0b01010101),
            create__m256i_from([i64::MAX, i64::MAX, i64::MAX, i64::MAX]),
        ));
        check_array_equality(&result, &[-1, 9223372036854775807, -1, 9223372036854775807, -1, 9223372036854775807, -1, 9223372036854775807]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi64(create__m512i_from([i64::MAX, i64::MAX, i64::MAX, i64::MAX, i64::MAX, i64::MAX, i64::MAX, i64::MAX]), create__mmask8_from(0b01010101), create__m256i_from([i64::MAX, i64::MAX, i64::MAX, i64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi64(create_random__m512i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi64_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_mask_cvtepi32_epi64(
            create__m512i_from([0, 0, 0, 0, 0, 0, 0, 0]),
            create__mmask8_from(0b01010101),
            create__m256i_from([0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi64(create__m512i_from([0, 0, 0, 0, 0, 0, 0, 0]), create__mmask8_from(0b01010101), create__m256i_from([0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi64(create_random__m512i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi64_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_mask_cvtepi32_epi64(
            create__m512i_from([-1, -1, -1, -1, -1, -1, -1, -1]),
            create__mmask8_from(0b01010101),
            create__m256i_from([-1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi64(create__m512i_from([-1, -1, -1, -1, -1, -1, -1, -1]), create__mmask8_from(0b01010101), create__m256i_from([-1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi64(create_random__m512i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi64_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_mask_cvtepi32_epi64(
            create__m512i_from([i64::MIN, i64::MAX, 0, -1, i64::MIN, i64::MAX, 0, -1]),
            create__mmask8_from(0b01010101),
            create__m256i_from([i64::MIN, i64::MAX, 0, -1]),
        ));
        check_array_equality(&result, &[0, 9223372036854775807, -1, -1, 0, 9223372036854775807, -1, -1]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi64(create__m512i_from([i64::MIN, i64::MAX, 0, -1, i64::MIN, i64::MAX, 0, -1]), create__mmask8_from(0b01010101), create__m256i_from([i64::MIN, i64::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi64(create_random__m512i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi64_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_mask_cvtepi32_epi64(
            create__m512i_from([
                i64::MIN,
                i64::MIN,
                i64::MIN,
                i64::MIN,
                i64::MIN,
                i64::MIN,
                i64::MIN,
                i64::MIN,
            ]),
            create__mmask8_from(0b01010101),
            create__m256i_from([i64::MAX, i64::MAX, i64::MAX, i64::MAX]),
        ));
        check_array_equality(&result, &[-1, -9223372036854775808, -1, -9223372036854775808, -1, -9223372036854775808, -1, -9223372036854775808]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi64(create__m512i_from([i64::MIN, i64::MIN, i64::MIN, i64::MIN, i64::MIN, i64::MIN, i64::MIN, i64::MIN]), create__mmask8_from(0b01010101), create__m256i_from([i64::MAX, i64::MAX, i64::MAX, i64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi64(create_random__m512i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi64_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_mask_cvtepi32_epi64(
            create__m512i_from([
                i64::MAX,
                i64::MAX,
                i64::MAX,
                i64::MAX,
                i64::MAX,
                i64::MAX,
                i64::MAX,
                i64::MAX,
            ]),
            create__mmask8_from(0b01010101),
            create__m256i_from([i64::MIN, i64::MIN, i64::MIN, i64::MIN]),
        ));
        check_array_equality(&result, &[0, 9223372036854775807, 0, 9223372036854775807, 0, 9223372036854775807, 0, 9223372036854775807]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi64(create__m512i_from([i64::MAX, i64::MAX, i64::MAX, i64::MAX, i64::MAX, i64::MAX, i64::MAX, i64::MAX]), create__mmask8_from(0b01010101), create__m256i_from([i64::MIN, i64::MIN, i64::MIN, i64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi64(create_random__m512i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi64_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi64_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi64_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[1, 0, 3, 0, 5, 0, 7, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi64() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi64_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi64_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m256i_from([0, -1, 2, -3]),
        ));
        check_array_equality(&result, &[0, 0, -1, 0, 2, 0, -3, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m256i_from([0, -1, 2, -3]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi64_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi64_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi64_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m256i_from([100, 200, 300, 400]),
        ));
        check_array_equality(&result, &[100, 0, 200, 0, 300, 0, 400, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m256i_from([100, 200, 300, 400]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi64_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi64_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi64_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m256i_from([i64::MIN, i64::MIN, i64::MIN, i64::MIN]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m256i_from([i64::MIN, i64::MIN, i64::MIN, i64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi64_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi64_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi64_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m256i_from([i64::MAX, i64::MAX, i64::MAX, i64::MAX]),
        ));
        check_array_equality(&result, &[-1, 0, -1, 0, -1, 0, -1, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m256i_from([i64::MAX, i64::MAX, i64::MAX, i64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi64_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi64_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi64_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m256i_from([0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m256i_from([0, 0, 0, 0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi64_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi64_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi64_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m256i_from([-1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[-1, 0, -1, 0, -1, 0, -1, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m256i_from([-1, -1, -1, -1]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi64_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi64_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi64_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512i_to_i64_array(_mm512_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m256i_from([i64::MIN, i64::MAX, 0, -1]),
        ));
        check_array_equality(&result, &[0, 0, -1, 0, 0, 0, -1, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m256i_from([i64::MIN, i64::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi64_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi64_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_mask_cvtepi32_epi64(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([9, 10, 11, 12]),
        ));
        check_array_equality(&result, &[9, 17179869187, 11, 34359738375]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi64(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([9, 10, 11, 12]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi64(create_random__m256i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi64() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi64_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_mask_cvtepi32_epi64(
            create__m256i_from([0, -1, 2, -3]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([10, 9]),
        ));
        check_array_equality(&result, &[10, -1, 9, -3]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi64(create__m256i_from([0, -1, 2, -3]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([10, 9]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi64(create_random__m256i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi64_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_mask_cvtepi32_epi64(
            create__m256i_from([100, 200, 300, 400]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([110, 210]),
        ));
        check_array_equality(&result, &[110, 200, 210, 400]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi64(create__m256i_from([100, 200, 300, 400]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([110, 210]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi64(create_random__m256i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi64_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_mask_cvtepi32_epi64(
            create__m256i_from([i64::MIN, i64::MIN, i64::MIN, i64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([i64::MIN, i64::MIN]),
        ));
        check_array_equality(&result, &[0, -9223372036854775808, 0, -9223372036854775808]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi64(create__m256i_from([i64::MIN, i64::MIN, i64::MIN, i64::MIN]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([i64::MIN, i64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi64(create_random__m256i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi64_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_mask_cvtepi32_epi64(
            create__m256i_from([i64::MAX, i64::MAX, i64::MAX, i64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([i64::MAX, i64::MAX]),
        ));
        check_array_equality(&result, &[-1, 9223372036854775807, -1, 9223372036854775807]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi64(create__m256i_from([i64::MAX, i64::MAX, i64::MAX, i64::MAX]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([i64::MAX, i64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi64(create_random__m256i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi64_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_mask_cvtepi32_epi64(
            create__m256i_from([0, 0, 0, 0]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi64(create__m256i_from([0, 0, 0, 0]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi64(create_random__m256i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi64_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_mask_cvtepi32_epi64(
            create__m256i_from([-1, -1, -1, -1]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([-1, -1]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi64(create__m256i_from([-1, -1, -1, -1]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([-1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi64(create_random__m256i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi64_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_mask_cvtepi32_epi64(
            create__m256i_from([i64::MIN, i64::MAX, 0, -1]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([i64::MIN, i64::MAX]),
        ));
        check_array_equality(&result, &[0, 9223372036854775807, -1, -1]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi64(create__m256i_from([i64::MIN, i64::MAX, 0, -1]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([i64::MIN, i64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi64(create_random__m256i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi64_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_mask_cvtepi32_epi64(
            create__m256i_from([i64::MIN, i64::MIN, i64::MIN, i64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([i64::MAX, i64::MAX]),
        ));
        check_array_equality(&result, &[-1, -9223372036854775808, -1, -9223372036854775808]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi64(create__m256i_from([i64::MIN, i64::MIN, i64::MIN, i64::MIN]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([i64::MAX, i64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi64(create_random__m256i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi64_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_mask_cvtepi32_epi64(
            create__m256i_from([i64::MAX, i64::MAX, i64::MAX, i64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([i64::MIN, i64::MIN]),
        ));
        check_array_equality(&result, &[0, 9223372036854775807, 0, 9223372036854775807]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi64(create__m256i_from([i64::MAX, i64::MAX, i64::MAX, i64::MAX]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([i64::MIN, i64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi64(create_random__m256i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi64_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi64_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi64_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_array_equality(&result, &[1, 0, 3, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi64() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi64_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi64_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([0, -1]),
        ));
        check_array_equality(&result, &[0, 0, -1, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m128i_from_i64_array([0, -1]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi64_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi64_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi64_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([100, 200]),
        ));
        check_array_equality(&result, &[100, 0, 200, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m128i_from_i64_array([100, 200]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi64_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi64_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi64_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([i64::MIN, i64::MIN]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m128i_from_i64_array([i64::MIN, i64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi64_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi64_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi64_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([i64::MAX, i64::MAX]),
        ));
        check_array_equality(&result, &[-1, 0, -1, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m128i_from_i64_array([i64::MAX, i64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi64_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi64_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi64_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m128i_from_i64_array([0, 0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi64_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi64_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi64_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([-1, -1]),
        ));
        check_array_equality(&result, &[-1, 0, -1, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m128i_from_i64_array([-1, -1]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi64_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi64_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi64_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256i_to_i64_array(_mm256_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([i64::MIN, i64::MAX]),
        ));
        check_array_equality(&result, &[0, 0, -1, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m128i_from_i64_array([i64::MIN, i64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi64_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi64_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi64_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_mask_cvtepi32_epi64(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[5, 17179869187]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi64(create__m128i_from_i32_array([1, 2, 3, 4]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi64(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi64() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi64_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi64_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_mask_cvtepi32_epi64(
            create__m128i_from_i64_array([0, -1]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([10, 9]),
        ));
        check_array_equality(&result, &[10, -1]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi64(create__m128i_from_i64_array([0, -1]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([10, 9]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi64(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi64_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi64_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi64_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_mask_cvtepi32_epi64(
            create__m128i_from_i64_array([100, 200]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([110, 210]),
        ));
        check_array_equality(&result, &[110, 200]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi64(create__m128i_from_i64_array([100, 200]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([110, 210]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi64(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi64_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi64_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi64_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_mask_cvtepi32_epi64(
            create__m128i_from_i64_array([i64::MIN, i64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([i64::MIN, i64::MIN]),
        ));
        check_array_equality(&result, &[0, -9223372036854775808]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi64(create__m128i_from_i64_array([i64::MIN, i64::MIN]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([i64::MIN, i64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi64(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi64_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi64_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi64_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_mask_cvtepi32_epi64(
            create__m128i_from_i64_array([i64::MAX, i64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([i64::MAX, i64::MAX]),
        ));
        check_array_equality(&result, &[-1, 9223372036854775807]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi64(create__m128i_from_i64_array([i64::MAX, i64::MAX]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([i64::MAX, i64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi64(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi64_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi64_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi64_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_mask_cvtepi32_epi64(
            create__m128i_from_i64_array([0, 0]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([0, 0]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi64(create__m128i_from_i64_array([0, 0]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi64(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi64_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi64_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi64_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_mask_cvtepi32_epi64(
            create__m128i_from_i64_array([-1, -1]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([-1, -1]),
        ));
        check_array_equality(&result, &[-1, -1]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi64(create__m128i_from_i64_array([-1, -1]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([-1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi64(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi64_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi64_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi64_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_mask_cvtepi32_epi64(
            create__m128i_from_i64_array([i64::MIN, i64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([i64::MIN, i64::MAX]),
        ));
        check_array_equality(&result, &[0, 9223372036854775807]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi64(create__m128i_from_i64_array([i64::MIN, i64::MAX]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([i64::MIN, i64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi64(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi64_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi64_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi64_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_mask_cvtepi32_epi64(
            create__m128i_from_i64_array([i64::MIN, i64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([i64::MAX, i64::MAX]),
        ));
        check_array_equality(&result, &[-1, -9223372036854775808]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi64(create__m128i_from_i64_array([i64::MIN, i64::MIN]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([i64::MAX, i64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi64(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi64_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi64_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi64_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_mask_cvtepi32_epi64(
            create__m128i_from_i64_array([i64::MAX, i64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([i64::MIN, i64::MIN]),
        ));
        check_array_equality(&result, &[0, 9223372036854775807]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi64(create__m128i_from_i64_array([i64::MAX, i64::MAX]), create__mmask8_from(0b01010101), create__m128i_from_i64_array([i64::MIN, i64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi64(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi64_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi64_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi64_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_array_equality(&result, &[1, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi64() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi64_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi64_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([0, -1]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m128i_from_i64_array([0, -1]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi64_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi64_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi64_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([100, 200]),
        ));
        check_array_equality(&result, &[100, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m128i_from_i64_array([100, 200]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi64_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi64_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi64_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([i64::MIN, i64::MIN]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m128i_from_i64_array([i64::MIN, i64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi64_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi64_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi64_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([i64::MAX, i64::MAX]),
        ));
        check_array_equality(&result, &[-1, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m128i_from_i64_array([i64::MAX, i64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi64_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi64_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi64_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([0, 0]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m128i_from_i64_array([0, 0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi64_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi64_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi64_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([-1, -1]),
        ));
        check_array_equality(&result, &[-1, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m128i_from_i64_array([-1, -1]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi64_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi64_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi64_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i64_array(_mm_maskz_cvtepi32_epi64(
            create__mmask8_from(0b01010101),
            create__m128i_from_i64_array([i64::MIN, i64::MAX]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi64(create__mmask8_from(0b01010101), create__m128i_from_i64_array([i64::MIN, i64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi64(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi64_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi64_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_ps_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_cvtepi32_ps(create__m512i_from_i32_array([
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_ps(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_ps(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_ps_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_cvtepi32_ps(
            create__m512_from([
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        ));
        check_float_array_equality(&result, &[17.0, 2.0, 19.0, 4.0, 21.0, 6.0, 23.0, 8.0, 25.0, 10.0, 27.0, 12.0, 29.0, 14.0, 31.0, 16.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_ps(create__m512_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0]), create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_ps(create_random__m512(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_ps_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_cvtepi32_ps(
            create__m512_from([
                0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32,
                4.0f32, -5.0f32, 6.0f32, -7.0f32,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_float_array_equality(&result, &[1.0, -1.0, 3.0, -3.0, 5.0, -5.0, 7.0, -7.0, 9.0, -1.0, 11.0, -3.0, 13.0, -5.0, 15.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_ps(create__m512_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32, 0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]), create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_ps(create_random__m512(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_ps_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_cvtepi32_ps(
            create__m512_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32,
                1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_float_array_equality(&result, &[1.0, 200.0, 3.0, 400.0, 5.0, 600.0, 7.0, 800.0, 9.0, 1000.0, 11.0, 1200.0, 13.0, 1400.0, 15.0, 1600.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_ps(create__m512_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32, 900.0f32, 1000.0f32, 1100.0f32, 1200.0f32, 1300.0f32, 1400.0f32, 1500.0f32, 1600.0f32]), create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_ps(create_random__m512(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_ps_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_cvtepi32_ps(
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
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_float_array_equality(&result, &[1.0, -3.4028235e38, 3.0, -3.4028235e38, 5.0, -3.4028235e38, 7.0, -3.4028235e38, 9.0, -3.4028235e38, 11.0, -3.4028235e38, 13.0, -3.4028235e38, 15.0, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_ps(create__m512_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_ps(create_random__m512(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_ps_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_cvtepi32_ps(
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
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_float_array_equality(&result, &[1.0, 3.4028235e38, 3.0, 3.4028235e38, 5.0, 3.4028235e38, 7.0, 3.4028235e38, 9.0, 3.4028235e38, 11.0, 3.4028235e38, 13.0, 3.4028235e38, 15.0, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_ps(create__m512_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_ps(create_random__m512(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_ps_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_cvtepi32_ps(
            create__m512_from([
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0, 9.0, 0.0, 11.0, 0.0, 13.0, 0.0, 15.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_ps(create__m512_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_ps(create_random__m512(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_ps_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_cvtepi32_ps(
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
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_float_array_equality(&result, &[1.0, f32::NAN, 3.0, f32::NAN, 5.0, f32::NAN, 7.0, f32::NAN, 9.0, f32::NAN, 11.0, f32::NAN, 13.0, f32::NAN, 15.0, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_ps(create__m512_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_ps(create_random__m512(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_mask_cvtepi32_ps(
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
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_float_array_equality(&result, &[1.0, -f32::INFINITY, 3.0, 5.877472e-39, 5.0, -f32::INFINITY, 7.0, 5.877472e-39, 9.0, -f32::INFINITY, 11.0, 5.877472e-39, 13.0, -f32::INFINITY, 15.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_ps(create__m512_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_ps(create_random__m512(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_ps_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512_to_f32_array(_mm512_maskz_cvtepi32_ps(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0, 9.0, 0.0, 11.0, 0.0, 13.0, 0.0, 15.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_ps(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_ps(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_ps_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_cvtepi32_ps(
            create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_float_array_equality(&result, &[9.0, 2.0, 11.0, 4.0, 13.0, 6.0, 15.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_ps(create__m256_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_ps(create_random__m256(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_ps_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_cvtepi32_ps(
            create__m256_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[1.0, -1.0, 3.0, -3.0, 5.0, -5.0, 7.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_ps(create__m256_from([0.0f32, -1.0f32, 2.0f32, -3.0f32, 4.0f32, -5.0f32, 6.0f32, -7.0f32]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_ps(create_random__m256(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_ps_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_cvtepi32_ps(
            create__m256_from([
                100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32,
            ]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[1.0, 200.0, 3.0, 400.0, 5.0, 600.0, 7.0, 800.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_ps(create__m256_from([100.0f32, 200.0f32, 300.0f32, 400.0f32, 500.0f32, 600.0f32, 700.0f32, 800.0f32]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_ps(create_random__m256(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_ps_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_cvtepi32_ps(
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
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[1.0, -3.4028235e38, 3.0, -3.4028235e38, 5.0, -3.4028235e38, 7.0, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_ps(create__m256_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_ps(create_random__m256(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_ps_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_cvtepi32_ps(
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
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[1.0, 3.4028235e38, 3.0, 3.4028235e38, 5.0, 3.4028235e38, 7.0, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_ps(create__m256_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_ps(create_random__m256(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_cvtepi32_ps(
            create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_ps(create__m256_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_ps(create_random__m256(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_cvtepi32_ps(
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
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[1.0, f32::NAN, 3.0, f32::NAN, 5.0, f32::NAN, 7.0, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_ps(create__m256_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_ps(create_random__m256(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_mask_cvtepi32_ps(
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
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[1.0, -f32::INFINITY, 3.0, 5.877472e-39, 5.0, -f32::INFINITY, 7.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_ps(create__m256_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_ps(create_random__m256(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_ps_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256_to_f32_array(_mm256_maskz_cvtepi32_ps(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_ps(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_ps(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_ps_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_cvtepi32_ps(
            create__m128_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 7.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_ps(create__m128_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_ps(create_random__m128(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_ps_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_cvtepi32_ps(
            create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, -1.0, 3.0, -3.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_ps(create__m128_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_ps(create_random__m128(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_ps_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_ps_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_ps_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_cvtepi32_ps(
            create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, 200.0, 3.0, 400.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_ps(create__m128_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_ps(create_random__m128(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_ps_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_ps_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_ps_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_cvtepi32_ps(
            create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, -3.4028235e38, 3.0, -3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_ps(create__m128_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_ps(create_random__m128(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_ps_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_ps_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_ps_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_cvtepi32_ps(
            create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, 3.4028235e38, 3.0, 3.4028235e38]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_ps(create__m128_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_ps(create_random__m128(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_ps_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_ps_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_ps_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_cvtepi32_ps(
            create__m128_from([0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_ps(create__m128_from([0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_ps(create_random__m128(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_ps_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_ps_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_ps_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_cvtepi32_ps(
            create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, f32::NAN, 3.0, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_ps(create__m128_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_ps(create_random__m128(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_ps_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_ps_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_ps_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_mask_cvtepi32_ps(
            create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, -f32::INFINITY, 3.0, 5.877472e-39]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_ps(create__m128_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_ps(create_random__m128(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_ps_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_ps_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_ps_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128_to_f32_array(_mm_maskz_cvtepi32_ps(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_cvtepi32_ps(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_ps(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_ps_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_pd_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_cvtepi32_pd(create__m256i_from_i32_array([
            1, 2, 3, 4, 5, 6, 7, 8,
        ])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_cvtepi32_pd(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_pd(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_pd_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_cvtepi32_pd(
            create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_float_array_equality(&result, &[9.0, 2.0, 11.0, 4.0, 13.0, 6.0, 15.0, 8.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_pd(create__m512d_from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_pd(create_random__m512d(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_pd_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_cvtepi32_pd(
            create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[1.0, -1.0, 3.0, -3.0, 5.0, -5.0, 7.0, -7.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_pd(create__m512d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64, 4.0f64, -5.0f64, 6.0f64, -7.0f64]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_pd(create_random__m512d(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_pd_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_cvtepi32_pd(
            create__m512d_from([
                100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64,
            ]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[1.0, 200.0, 3.0, 400.0, 5.0, 600.0, 7.0, 800.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_pd(create__m512d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64, 500.0f64, 600.0f64, 700.0f64, 800.0f64]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_pd(create_random__m512d(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_pd_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_cvtepi32_pd(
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
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[1.0, -1.7976931348623157e308, 3.0, -1.7976931348623157e308, 5.0, -1.7976931348623157e308, 7.0, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_pd(create__m512d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_pd(create_random__m512d(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_pd_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_cvtepi32_pd(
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
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[1.0, 1.7976931348623157e308, 3.0, 1.7976931348623157e308, 5.0, 1.7976931348623157e308, 7.0, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_pd(create__m512d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_pd(create_random__m512d(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_pd_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_cvtepi32_pd(
            create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_pd(create__m512d_from([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_pd(create_random__m512d(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_pd_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_cvtepi32_pd(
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
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[1.0, f64::NAN, 3.0, f64::NAN, 5.0, f64::NAN, 7.0, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_pd(create__m512d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_pd(create_random__m512d(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_mask_cvtepi32_pd(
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
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[1.0, -f64::INFINITY, 3.0, 1.1125369292536007e-308, 5.0, -f64::INFINITY, 7.0, 1.1125369292536007e-308]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_pd(create__m512d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_pd(create_random__m512d(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_pd_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m512d_to_f64_array(_mm512_maskz_cvtepi32_pd(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0, 5.0, 0.0, 7.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_pd(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_pd(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_pd_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_cvtepi32_pd(
            create__m256d_from([1.0, 2.0, 3.0, 4.0]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        ));
        check_float_array_equality(&result, &[5.0, 2.0, 7.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_pd(create__m256d_from([1.0, 2.0, 3.0, 4.0]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_pd(create_random__m256d(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_pd_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_cvtepi32_pd(
            create__m256d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, -1.0, 3.0, -3.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_pd(create__m256d_from([0.0f64, -1.0f64, 2.0f64, -3.0f64]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_pd(create_random__m256d(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_pd_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_cvtepi32_pd(
            create__m256d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, 200.0, 3.0, 400.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_pd(create__m256d_from([100.0f64, 200.0f64, 300.0f64, 400.0f64]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_pd(create_random__m256d(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_pd_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_cvtepi32_pd(
            create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, -1.7976931348623157e308, 3.0, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_pd(create__m256d_from([f64::MIN, f64::MIN, f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_pd(create_random__m256d(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_pd_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_cvtepi32_pd(
            create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, 1.7976931348623157e308, 3.0, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_pd(create__m256d_from([f64::MAX, f64::MAX, f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_pd(create_random__m256d(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_cvtepi32_pd(
            create__m256d_from([0.0, 0.0, 0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_pd(create__m256d_from([0.0, 0.0, 0.0, 0.0]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_pd(create_random__m256d(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_cvtepi32_pd(
            create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, f64::NAN, 3.0, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_pd(create__m256d_from([f64::NAN, f64::NAN, f64::NAN, f64::NAN]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_pd(create_random__m256d(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_mask_cvtepi32_pd(
            create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, -f64::INFINITY, 3.0, 1.1125369292536007e-308]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_pd(create__m256d_from([f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::MIN_POSITIVE / 2.0]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_pd(create_random__m256d(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_pd_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m256d_to_f64_array(_mm256_maskz_cvtepi32_pd(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0, 3.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_maskz_cvtepi32_pd(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_pd(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_pd_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_cvtepi32_pd(
            create__m128d_from([1.0, 2.0]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([3, 4, 5, 6]),
        ));
        check_float_array_equality(&result, &[3.0, 2.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_pd(create__m128d_from([1.0, 2.0]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([3, 4, 5, 6]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_pd(create_random__m128d(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_pd_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_cvtepi32_pd(
            create__m128d_from([0.0f64, -1.0f64]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, -1.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_pd(create__m128d_from([0.0f64, -1.0f64]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_pd(create_random__m128d(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_pd_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_pd_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_pd_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_cvtepi32_pd(
            create__m128d_from([100.0f64, 200.0f64]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, 200.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_pd(create__m128d_from([100.0f64, 200.0f64]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_pd(create_random__m128d(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_pd_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_pd_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_pd_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_cvtepi32_pd(
            create__m128d_from([f64::MIN, f64::MIN]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, -1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_pd(create__m128d_from([f64::MIN, f64::MIN]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_pd(create_random__m128d(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_pd_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_pd_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_pd_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_cvtepi32_pd(
            create__m128d_from([f64::MAX, f64::MAX]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, 1.7976931348623157e308]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_pd(create__m128d_from([f64::MAX, f64::MAX]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_pd(create_random__m128d(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_pd_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_pd_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_pd_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_cvtepi32_pd(
            create__m128d_from([0.0, 0.0]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_pd(create__m128d_from([0.0, 0.0]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_pd(create_random__m128d(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_pd_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_pd_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_pd_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_cvtepi32_pd(
            create__m128d_from([f64::NAN, f64::NAN]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_pd(create__m128d_from([f64::NAN, f64::NAN]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_pd(create_random__m128d(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_pd_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_pd_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_pd_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_mask_cvtepi32_pd(
            create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_pd(create__m128d_from([f64::INFINITY, f64::NEG_INFINITY]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_pd(create_random__m128d(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_pd_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_pd_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_pd_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128d_to_f64_array(_mm_maskz_cvtepi32_pd(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_float_array_equality(&result, &[1.0, 0.0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_cvtepi32_pd(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_pd(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_pd_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi16_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_cvtepi32_epi16(create__m512i_from_i32_array([
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
        ])));
        check_array_equality(&result, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi16(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi16(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi16() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi16_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi16_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_cvtepi32_epi16(create__m512i_from_i16_array([
            0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6,
            -7,
        ])));
        check_array_equality(&result, &[0, 2, 4, 6, 0, 2, 4, 6, 0, 2, 4, 6, 0, 2, 4, 6]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi16(create__m512i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi16(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi16_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi16_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi16_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_cvtepi32_epi16(create__m512i_from_i16_array([
            100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600, 1700, 1800, 1900,
            2000, 2100, 2200, 2300, 2400, 2500, 2600, 2700, 2800, 2900, 3000, 3100, 3200,
        ])));
        check_array_equality(&result, &[100, 300, 500, 700, 900, 1100, 1300, 1500, 1700, 1900, 2100, 2300, 2500, 2700, 2900, 3100]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi16(create__m512i_from_i16_array([100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600, 1700, 1800, 1900, 2000, 2100, 2200, 2300, 2400, 2500, 2600, 2700, 2800, 2900, 3000, 3100, 3200]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi16(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi16_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi16_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi16_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_cvtepi32_epi16(create__m512i_from_i16_array([
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
        ])));
        check_array_equality(&result, &[-32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi16(create__m512i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi16(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi16_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi16_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi16_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_cvtepi32_epi16(create__m512i_from_i16_array([
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
        ])));
        check_array_equality(&result, &[32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi16(create__m512i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi16(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi16_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi16_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi16_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_cvtepi32_epi16(create__m512i_from_i16_array([
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ])));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi16(create__m512i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi16(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi16_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi16_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi16_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_cvtepi32_epi16(create__m512i_from_i16_array([
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
            -1, -1, -1, -1, -1,
        ])));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi16(create__m512i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi16(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi16_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi16_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi16_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_cvtepi32_epi16(create__m512i_from_i16_array([
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
        ])));
        check_array_equality(&result, &[-32768, 0, -32768, 0, -32768, 0, -32768, 0, -32768, 0, -32768, 0, -32768, 0, -32768, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi16(create__m512i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi16(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi16_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi16_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_mask_cvtepi32_epi16(
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24]),
        ));
        check_array_equality(&result, &[9, 0, 11, 0, 13, 0, 15, 0, 17, 0, 19, 0, 21, 0, 23, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi16(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]), create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cvtepi32_epi16(create_random__m256i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi16() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi16_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_mask_cvtepi32_epi16(
            create__m256i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i16_array([
                10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14,
                5, 16, 3,
            ]),
        ));
        check_array_equality(&result, &[10, -1, 14, -3, 10, -5, 14, -7, 10, -1, 14, -3, 10, -5, 14, -7]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi16(create__m256i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]), create__mmask16_from(0b0101010101010101), create__m512i_from_i16_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cvtepi32_epi16(create_random__m256i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi16_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_mask_cvtepi32_epi16(
            create__m256i_from_i16_array([
                100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i16_array([
                110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610, 1710, 1810,
                1910, 2010, 2110, 2210, 2310, 2410, 2510, 2610, 2710, 2810, 2910, 3010, 3110, 3210,
            ]),
        ));
        check_array_equality(&result, &[110, 200, 510, 400, 910, 600, 1310, 800, 1710, 1000, 2110, 1200, 2510, 1400, 2910, 1600]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi16(create__m256i_from_i16_array([100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600]), create__mmask16_from(0b0101010101010101), create__m512i_from_i16_array([110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610, 1710, 1810, 1910, 2010, 2110, 2210, 2310, 2410, 2510, 2610, 2710, 2810, 2910, 3010, 3110, 3210]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cvtepi32_epi16(create_random__m256i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi16_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_mask_cvtepi32_epi16(
            create__m256i_from_i16_array([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i16_array([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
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
        check_array_equality(&result, &[-32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi16(create__m256i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create__mmask16_from(0b0101010101010101), create__m512i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cvtepi32_epi16(create_random__m256i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi16_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_mask_cvtepi32_epi16(
            create__m256i_from_i16_array([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i16_array([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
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
        check_array_equality(&result, &[32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi16(create__m256i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create__mmask16_from(0b0101010101010101), create__m512i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cvtepi32_epi16(create_random__m256i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi16_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_mask_cvtepi32_epi16(
            create__m256i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i16_array([
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            ]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi16(create__m256i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create__mmask16_from(0b0101010101010101), create__m512i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cvtepi32_epi16(create_random__m256i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi16_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_mask_cvtepi32_epi16(
            create__m256i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i16_array([
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
                -1, -1, -1, -1, -1, -1,
            ]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi16(create__m256i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]), create__mmask16_from(0b0101010101010101), create__m512i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cvtepi32_epi16(create_random__m256i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi16_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_mask_cvtepi32_epi16(
            create__m256i_from_i16_array([
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i16_array([
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
            ]),
        ));
        check_array_equality(&result, &[-32768, 32767, -32768, -1, -32768, 32767, -32768, -1, -32768, 32767, -32768, -1, -32768, 32767, -32768, -1]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi16(create__m256i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]), create__mmask16_from(0b0101010101010101), create__m512i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cvtepi32_epi16(create_random__m256i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi16_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_mask_cvtepi32_epi16(
            create__m256i_from_i16_array([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i16_array([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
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
        check_array_equality(&result, &[32767, -32768, 32767, -32768, 32767, -32768, 32767, -32768, 32767, -32768, 32767, -32768, 32767, -32768, 32767, -32768]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi16(create__m256i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create__mmask16_from(0b0101010101010101), create__m512i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cvtepi32_epi16(create_random__m256i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi16_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_mask_cvtepi32_epi16(
            create__m256i_from_i16_array([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i16_array([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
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
        check_array_equality(&result, &[-32768, 32767, -32768, 32767, -32768, 32767, -32768, 32767, -32768, 32767, -32768, 32767, -32768, 32767, -32768, 32767]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi16(create__m256i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create__mmask16_from(0b0101010101010101), create__m512i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ =
                _mm512_mask_cvtepi32_epi16(create_random__m256i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi16_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi16_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi16_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_maskz_cvtepi32_epi16(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[1, 0, 3, 0, 5, 0, 7, 0, 9, 0, 11, 0, 13, 0, 15, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi16(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi16(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi16() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi16_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi16_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_maskz_cvtepi32_epi16(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i16_array([
                0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4,
                -5, 6, -7,
            ]),
        ));
        check_array_equality(&result, &[0, 0, 4, 0, 0, 0, 4, 0, 0, 0, 4, 0, 0, 0, 4, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi16(create__mmask16_from(0b0101010101010101), create__m512i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi16(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi16_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi16_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi16_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_maskz_cvtepi32_epi16(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i16_array([
                100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600, 1700, 1800,
                1900, 2000, 2100, 2200, 2300, 2400, 2500, 2600, 2700, 2800, 2900, 3000, 3100, 3200,
            ]),
        ));
        check_array_equality(&result, &[100, 0, 500, 0, 900, 0, 1300, 0, 1700, 0, 2100, 0, 2500, 0, 2900, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi16(create__mmask16_from(0b0101010101010101), create__m512i_from_i16_array([100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600, 1700, 1800, 1900, 2000, 2100, 2200, 2300, 2400, 2500, 2600, 2700, 2800, 2900, 3000, 3100, 3200]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi16(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi16_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi16_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi16_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_maskz_cvtepi32_epi16(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i16_array([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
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
        check_array_equality(&result, &[-32768, 0, -32768, 0, -32768, 0, -32768, 0, -32768, 0, -32768, 0, -32768, 0, -32768, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi16(create__mmask16_from(0b0101010101010101), create__m512i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi16(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi16_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi16_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi16_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_maskz_cvtepi32_epi16(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i16_array([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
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
        check_array_equality(&result, &[32767, 0, 32767, 0, 32767, 0, 32767, 0, 32767, 0, 32767, 0, 32767, 0, 32767, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi16(create__mmask16_from(0b0101010101010101), create__m512i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi16(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi16_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi16_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi16_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_maskz_cvtepi32_epi16(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i16_array([
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            ]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi16(create__mmask16_from(0b0101010101010101), create__m512i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi16(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi16_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi16_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi16_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_maskz_cvtepi32_epi16(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i16_array([
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
                -1, -1, -1, -1, -1, -1,
            ]),
        ));
        check_array_equality(&result, &[-1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi16(create__mmask16_from(0b0101010101010101), create__m512i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi16(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi16_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi16_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi16_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m256i_to_i16_array(_mm512_maskz_cvtepi32_epi16(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i16_array([
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
            ]),
        ));
        check_array_equality(&result, &[-32768, 0, -32768, 0, -32768, 0, -32768, 0, -32768, 0, -32768, 0, -32768, 0, -32768, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi16(create__mmask16_from(0b0101010101010101), create__m512i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi16(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi16_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi16_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cvtepi32_epi16_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_cvtepi32_epi16(create__m256i_from_i32_array([
            1, 2, 3, 4, 5, 6, 7, 8,
        ])));
        check_array_equality(&result, &[1, 2, 3, 4, 5, 6, 7, 8]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_cvtepi32_epi16(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtepi32_epi16(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cvtepi32_epi16() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cvtepi32_epi16_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cvtepi32_epi16_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_cvtepi32_epi16(create__m256i_from_i16_array([
            0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7,
        ])));
        check_array_equality(&result, &[0, 2, 4, 6, 0, 2, 4, 6]).map_err(|e| crate::cpu::with_call(e, "_mm256_cvtepi32_epi16(create__m256i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtepi32_epi16(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cvtepi32_epi16_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cvtepi32_epi16_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cvtepi32_epi16_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_cvtepi32_epi16(create__m256i_from_i16_array([
            100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600,
        ])));
        check_array_equality(&result, &[100, 300, 500, 700, 900, 1100, 1300, 1500]).map_err(|e| crate::cpu::with_call(e, "_mm256_cvtepi32_epi16(create__m256i_from_i16_array([100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtepi32_epi16(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cvtepi32_epi16_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cvtepi32_epi16_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cvtepi32_epi16_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_cvtepi32_epi16(create__m256i_from_i16_array([
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
        ])));
        check_array_equality(&result, &[-32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768]).map_err(|e| crate::cpu::with_call(e, "_mm256_cvtepi32_epi16(create__m256i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtepi32_epi16(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cvtepi32_epi16_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cvtepi32_epi16_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cvtepi32_epi16_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_cvtepi32_epi16(create__m256i_from_i16_array([
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
        ])));
        check_array_equality(&result, &[32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767]).map_err(|e| crate::cpu::with_call(e, "_mm256_cvtepi32_epi16(create__m256i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtepi32_epi16(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cvtepi32_epi16_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cvtepi32_epi16_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cvtepi32_epi16_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_cvtepi32_epi16(create__m256i_from_i16_array([
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ])));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_cvtepi32_epi16(create__m256i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtepi32_epi16(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cvtepi32_epi16_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cvtepi32_epi16_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cvtepi32_epi16_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_cvtepi32_epi16(create__m256i_from_i16_array([
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        ])));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "_mm256_cvtepi32_epi16(create__m256i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtepi32_epi16(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cvtepi32_epi16_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cvtepi32_epi16_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cvtepi32_epi16_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_cvtepi32_epi16(create__m256i_from_i16_array([
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
        ])));
        check_array_equality(&result, &[-32768, 0, -32768, 0, -32768, 0, -32768, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_cvtepi32_epi16(create__m256i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtepi32_epi16(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cvtepi32_epi16_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cvtepi32_epi16_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_mask_cvtepi32_epi16(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([5, 6, 7, 8, 9, 10, 11, 12]),
        ));
        check_array_equality(&result, &[5, 0, 7, 0, 9, 0, 11, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi16(create__m128i_from_i32_array([1, 2, 3, 4]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([5, 6, 7, 8, 9, 10, 11, 12]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi16() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi16_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_mask_cvtepi32_epi16(
            create__m128i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i16_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]),
        ));
        check_array_equality(&result, &[10, -1, 14, -3, 10, -5, 14, -7]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi16(create__m128i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7]), create__mmask8_from(0b01010101), create__m256i_from_i16_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi16_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_mask_cvtepi32_epi16(
            create__m128i_from_i16_array([100, 200, 300, 400, 500, 600, 700, 800]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i16_array([
                110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610,
            ]),
        ));
        check_array_equality(&result, &[110, 200, 510, 400, 910, 600, 1310, 800]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi16(create__m128i_from_i16_array([100, 200, 300, 400, 500, 600, 700, 800]), create__mmask8_from(0b01010101), create__m256i_from_i16_array([110, 210, 310, 410, 510, 610, 710, 810, 910, 1010, 1110, 1210, 1310, 1410, 1510, 1610]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi16_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_mask_cvtepi32_epi16(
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
            create__mmask8_from(0b01010101),
            create__m256i_from_i16_array([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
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
        check_array_equality(&result, &[-32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi16(create__m128i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create__mmask8_from(0b01010101), create__m256i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi16_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_mask_cvtepi32_epi16(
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
            create__mmask8_from(0b01010101),
            create__m256i_from_i16_array([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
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
        check_array_equality(&result, &[32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi16(create__m128i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create__mmask8_from(0b01010101), create__m256i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi16_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_mask_cvtepi32_epi16(
            create__m128i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi16(create__m128i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0]), create__mmask8_from(0b01010101), create__m256i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi16_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_mask_cvtepi32_epi16(
            create__m128i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi16(create__m128i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1]), create__mmask8_from(0b01010101), create__m256i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi16_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_mask_cvtepi32_epi16(
            create__m128i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i16_array([
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
            ]),
        ));
        check_array_equality(&result, &[-32768, 32767, -32768, -1, -32768, 32767, -32768, -1]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi16(create__m128i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]), create__mmask8_from(0b01010101), create__m256i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi16_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_asym_min_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_mask_cvtepi32_epi16(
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
            create__mmask8_from(0b01010101),
            create__m256i_from_i16_array([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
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
        check_array_equality(&result, &[32767, -32768, 32767, -32768, 32767, -32768, 32767, -32768]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi16(create__m128i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create__mmask8_from(0b01010101), create__m256i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi16_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_asym_max_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_mask_cvtepi32_epi16(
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
            create__mmask8_from(0b01010101),
            create__m256i_from_i16_array([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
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
        check_array_equality(&result, &[-32768, 32767, -32768, 32767, -32768, 32767, -32768, 32767]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi16(create__m128i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create__mmask8_from(0b01010101), create__m256i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi16_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi16_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi16_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_maskz_cvtepi32_epi16(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[1, 0, 3, 0, 5, 0, 7, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi16(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi16(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi16() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi16_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi16_normal2_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_maskz_cvtepi32_epi16(
            create__mmask8_from(0b01010101),
            create__m256i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
        ));
        check_array_equality(&result, &[0, 0, 4, 0, 0, 0, 4, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi16(create__mmask8_from(0b01010101), create__m256i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi16(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi16_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi16_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi16_normal3_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_maskz_cvtepi32_epi16(
            create__mmask8_from(0b01010101),
            create__m256i_from_i16_array([
                100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600,
            ]),
        ));
        check_array_equality(&result, &[100, 0, 500, 0, 900, 0, 1300, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi16(create__mmask8_from(0b01010101), create__m256i_from_i16_array([100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi16(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi16_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi16_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi16_boundary_min_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_maskz_cvtepi32_epi16(
            create__mmask8_from(0b01010101),
            create__m256i_from_i16_array([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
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
        check_array_equality(&result, &[-32768, 0, -32768, 0, -32768, 0, -32768, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi16(create__mmask8_from(0b01010101), create__m256i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi16(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi16_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi16_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi16_boundary_max_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_maskz_cvtepi32_epi16(
            create__mmask8_from(0b01010101),
            create__m256i_from_i16_array([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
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
        check_array_equality(&result, &[32767, 0, 32767, 0, 32767, 0, 32767, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi16(create__mmask8_from(0b01010101), create__m256i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi16(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi16_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi16_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi16_boundary_zero_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_maskz_cvtepi32_epi16(
            create__mmask8_from(0b01010101),
            create__m256i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi16(create__mmask8_from(0b01010101), create__m256i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi16(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi16_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi16_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi16_boundary_allones_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_maskz_cvtepi32_epi16(
            create__mmask8_from(0b01010101),
            create__m256i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[-1, 0, -1, 0, -1, 0, -1, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi16(create__mmask8_from(0b01010101), create__m256i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi16(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi16_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi16_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi16_boundary_mixed_impl() -> Result<Verdict, String> {
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm256_maskz_cvtepi32_epi16(
            create__mmask8_from(0b01010101),
            create__m256i_from_i16_array([
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
                i16::MIN,
                i16::MAX,
                0,
                -1,
            ]),
        ));
        check_array_equality(&result, &[-32768, 0, -32768, 0, -32768, 0, -32768, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi16(create__mmask8_from(0b01010101), create__m256i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi16(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi16_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi16_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cvtepi32_epi16_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_cvtepi32_epi16(create__m128i_from_i32_array([1, 2, 3, 4])));
        check_array_equality(&result, &[1, 2, 3, 4, 0, 0, 0, 0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_cvtepi32_epi16(create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvtepi32_epi16(create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cvtepi32_epi16() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cvtepi32_epi16_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cvtepi32_epi16_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_cvtepi32_epi16(create__m128i_from_i16_array([
            0, -1, 2, -3, 4, -5, 6, -7,
        ])));
        check_array_equality(&result, &[0, 2, 4, 6, 0, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvtepi32_epi16(create__m128i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvtepi32_epi16(create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cvtepi32_epi16_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cvtepi32_epi16_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cvtepi32_epi16_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_cvtepi32_epi16(create__m128i_from_i16_array([
            100, 200, 300, 400, 500, 600, 700, 800,
        ])));
        check_array_equality(&result, &[100, 300, 500, 700, 0, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvtepi32_epi16(create__m128i_from_i16_array([100, 200, 300, 400, 500, 600, 700, 800]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvtepi32_epi16(create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cvtepi32_epi16_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cvtepi32_epi16_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cvtepi32_epi16_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_cvtepi32_epi16(create__m128i_from_i16_array([
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
        ])));
        check_array_equality(&result, &[-32768, -32768, -32768, -32768, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_cvtepi32_epi16(create__m128i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvtepi32_epi16(create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cvtepi32_epi16_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cvtepi32_epi16_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cvtepi32_epi16_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_cvtepi32_epi16(create__m128i_from_i16_array([
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
        ])));
        check_array_equality(&result, &[32767, 32767, 32767, 32767, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_cvtepi32_epi16(create__m128i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvtepi32_epi16(create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cvtepi32_epi16_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cvtepi32_epi16_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cvtepi32_epi16_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_cvtepi32_epi16(create__m128i_from_i16_array([
            0, 0, 0, 0, 0, 0, 0, 0,
        ])));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvtepi32_epi16(create__m128i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvtepi32_epi16(create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cvtepi32_epi16_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cvtepi32_epi16_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cvtepi32_epi16_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_cvtepi32_epi16(create__m128i_from_i16_array([
            -1, -1, -1, -1, -1, -1, -1, -1,
        ])));
        check_array_equality(&result, &[-1, -1, -1, -1, 0, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvtepi32_epi16(create__m128i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvtepi32_epi16(create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cvtepi32_epi16_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cvtepi32_epi16_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cvtepi32_epi16_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_cvtepi32_epi16(create__m128i_from_i16_array([
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
        ])));
        check_array_equality(&result, &[-32768, 0, -32768, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_cvtepi32_epi16(create__m128i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvtepi32_epi16(create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cvtepi32_epi16_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cvtepi32_epi16_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi16_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_mask_cvtepi32_epi16(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[5, 0, 7, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi16(create__m128i_from_i32_array([1, 2, 3, 4]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi16() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi16_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi16_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_mask_cvtepi32_epi16(
            create__m128i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i16_array([10, 9, 12, 7, 14, 5, 16, 3]),
        ));
        check_array_equality(&result, &[10, -1, 14, -3, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi16(create__m128i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7]), create__mmask8_from(0b01010101), create__m128i_from_i16_array([10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi16_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi16_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi16_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_mask_cvtepi32_epi16(
            create__m128i_from_i16_array([100, 200, 300, 400, 500, 600, 700, 800]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i16_array([110, 210, 310, 410, 510, 610, 710, 810]),
        ));
        check_array_equality(&result, &[110, 200, 510, 400, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi16(create__m128i_from_i16_array([100, 200, 300, 400, 500, 600, 700, 800]), create__mmask8_from(0b01010101), create__m128i_from_i16_array([110, 210, 310, 410, 510, 610, 710, 810]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi16_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi16_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi16_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_mask_cvtepi32_epi16(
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
            create__mmask8_from(0b01010101),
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
        check_array_equality(&result, &[-32768, -32768, -32768, -32768, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi16(create__m128i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create__mmask8_from(0b01010101), create__m128i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi16_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi16_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi16_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_mask_cvtepi32_epi16(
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
            create__mmask8_from(0b01010101),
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
        check_array_equality(&result, &[32767, 32767, 32767, 32767, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi16(create__m128i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create__mmask8_from(0b01010101), create__m128i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi16_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi16_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi16_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_mask_cvtepi32_epi16(
            create__m128i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi16(create__m128i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0]), create__mmask8_from(0b01010101), create__m128i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi16_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi16_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi16_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_mask_cvtepi32_epi16(
            create__m128i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi16(create__m128i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1]), create__mmask8_from(0b01010101), create__m128i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi16_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi16_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi16_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_mask_cvtepi32_epi16(
            create__m128i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]),
        ));
        check_array_equality(&result, &[-32768, 32767, -32768, -1, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi16(create__m128i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]), create__mmask8_from(0b01010101), create__m128i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi16_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi16_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi16_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_mask_cvtepi32_epi16(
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
            create__mmask8_from(0b01010101),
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
        check_array_equality(&result, &[32767, -32768, 32767, -32768, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi16(create__m128i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create__mmask8_from(0b01010101), create__m128i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi16_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi16_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi16_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_mask_cvtepi32_epi16(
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
            create__mmask8_from(0b01010101),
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
        check_array_equality(&result, &[-32768, 32767, -32768, 32767, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi16(create__m128i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create__mmask8_from(0b01010101), create__m128i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi16(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi16_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi16_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi16_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_maskz_cvtepi32_epi16(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_array_equality(&result, &[1, 0, 3, 0, 0, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_cvtepi32_epi16(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi16(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi16() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi16_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi16_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_maskz_cvtepi32_epi16(
            create__mmask8_from(0b01010101),
            create__m128i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7]),
        ));
        check_array_equality(&result, &[0, 0, 4, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi16(create__mmask8_from(0b01010101), create__m128i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi16(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi16_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi16_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi16_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_maskz_cvtepi32_epi16(
            create__mmask8_from(0b01010101),
            create__m128i_from_i16_array([100, 200, 300, 400, 500, 600, 700, 800]),
        ));
        check_array_equality(&result, &[100, 0, 500, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi16(create__mmask8_from(0b01010101), create__m128i_from_i16_array([100, 200, 300, 400, 500, 600, 700, 800]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi16(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi16_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi16_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi16_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_maskz_cvtepi32_epi16(
            create__mmask8_from(0b01010101),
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
        check_array_equality(&result, &[-32768, 0, -32768, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi16(create__mmask8_from(0b01010101), create__m128i_from_i16_array([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi16(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi16_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi16_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi16_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_maskz_cvtepi32_epi16(
            create__mmask8_from(0b01010101),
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
        check_array_equality(&result, &[32767, 0, 32767, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi16(create__mmask8_from(0b01010101), create__m128i_from_i16_array([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi16(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi16_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi16_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi16_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_maskz_cvtepi32_epi16(
            create__mmask8_from(0b01010101),
            create__m128i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi16(create__mmask8_from(0b01010101), create__m128i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi16(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi16_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi16_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi16_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_maskz_cvtepi32_epi16(
            create__mmask8_from(0b01010101),
            create__m128i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[-1, 0, -1, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi16(create__mmask8_from(0b01010101), create__m128i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi16(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi16_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi16_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi16_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i16_array(_mm_maskz_cvtepi32_epi16(
            create__mmask8_from(0b01010101),
            create__m128i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]),
        ));
        check_array_equality(&result, &[-32768, 0, -32768, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi16(create__mmask8_from(0b01010101), create__m128i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi16(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi16_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi16_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi8_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_cvtepi32_epi8(create__m512i_from_i32_array([
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
        ])));
        check_array_equality(&result, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi8(create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi8(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi8() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi8_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi8_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_cvtepi32_epi8(create__m512i_from_i8_array([
            0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6,
            -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4,
            -5, 6, -7,
        ])));
        check_array_equality(&result, &[0, 4, 0, 4, 0, 4, 0, 4, 0, 4, 0, 4, 0, 4, 0, 4]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi8(create__m512i_from_i8_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi8(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi8_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi8_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi8_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_cvtepi32_epi8(create__m512i_from_i8_array([
            100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64, -92, 8, 108, -48, 52, -104, -4,
            96, -60, 40, -116, -16, 84, -72, 28, -128, -28, 72, -84, 16, 116, -40, 60, -96, 4, 104, -52, 48, -108, -8,
            92, -64, 36, -120, -20, 80, -76, 24, 124, -32, 68, -88, 12, 112, -44, 56, -100, 0,
        ])));
        check_array_equality(&result, &[100, -12, -124, 20, -92, 52, -60, 84, -28, 116, 4, -108, 36, -76, 68, -44]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi8(create__m512i_from_i8_array([100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64, -92, 8, 108, -48, 52, -104, -4, 96, -60, 40, -116, -16, 84, -72, 28, -128, -28, 72, -84, 16, 116, -40, 60, -96, 4, 104, -52, 48, -108, -8, 92, -64, 36, -120, -20, 80, -76, 24, 124, -32, 68, -88, 12, 112, -44, 56, -100, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi8(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi8_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi8_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi8_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_cvtepi32_epi8(create__m512i_from_i8_array([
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
        ])));
        check_array_equality(&result, &[-128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi8(create__m512i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi8(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi8_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi8_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi8_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_cvtepi32_epi8(create__m512i_from_i8_array([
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
        ])));
        check_array_equality(&result, &[127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi8(create__m512i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi8(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi8_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi8_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi8_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_cvtepi32_epi8(create__m512i_from_i8_array([
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ])));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi8(create__m512i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi8(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi8_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi8_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi8_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_cvtepi32_epi8(create__m512i_from_i8_array([
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        ])));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi8(create__m512i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi8(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi8_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi8_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_cvtepi32_epi8_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_cvtepi32_epi8(create__m512i_from_i8_array([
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
        ])));
        check_array_equality(&result, &[-128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128]).map_err(|e| crate::cpu::with_call(e, "_mm512_cvtepi32_epi8(create__m512i_from_i8_array([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_cvtepi32_epi8(create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_cvtepi32_epi8_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_cvtepi32_epi8_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_mask_cvtepi32_epi8(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]),
        ));
        check_array_equality(&result, &[5, 0, 7, 0, 9, 0, 11, 0, 13, 0, 15, 0, 17, 0, 19, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi8(create__m128i_from_i32_array([1, 2, 3, 4]), create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi8() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi8_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_mask_cvtepi32_epi8(
            create__m128i_from_i8_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i8_array([
                10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14,
                5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9,
                12, 7, 14, 5, 16, 3,
            ]),
        ));
        check_array_equality(&result, &[10, -1, 10, -3, 10, -5, 10, -7, 10, -1, 10, -3, 10, -5, 10, -7]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi8(create__m128i_from_i8_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]), create__mmask16_from(0b0101010101010101), create__m512i_from_i8_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi8_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_mask_cvtepi32_epi8(
            create__m128i_from_i8_array([
                100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64,
            ]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i8_array([
                110, -46, 54, -102, -2, 98, -58, 42, -114, -14, 86, -70, 30, -126, -26, 74, -82, 18, 118, -38, 62, -94,
                6, 106, -50, 50, -106, -6, 94, -62, 38, -118, -18, 82, -74, 26, 126, -30, 70, -86, 14, 114, -42, 58,
                -98, 2, 102, -54, 46, -110, -10, 90, -66, 34, -122, -22, 78, -78, 22, 122, -34, 66, -90, 10,
            ]),
        ));
        check_array_equality(&result, &[110, -56, -114, -112, -82, 88, -50, 32, -18, -24, 14, -80, 46, 120, 78, 64]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi8(create__m128i_from_i8_array([100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64]), create__mmask16_from(0b0101010101010101), create__m512i_from_i8_array([110, -46, 54, -102, -2, 98, -58, 42, -114, -14, 86, -70, 30, -126, -26, 74, -82, 18, 118, -38, 62, -94, 6, 106, -50, 50, -106, -6, 94, -62, 38, -118, -18, 82, -74, 26, 126, -30, 70, -86, 14, 114, -42, 58, -98, 2, 102, -54, 46, -110, -10, 90, -66, 34, -122, -22, 78, -78, 22, 122, -34, 66, -90, 10]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi8_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_mask_cvtepi32_epi8(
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
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i8_array([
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
        check_array_equality(&result, &[-128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi8(create__m128i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]), create__mmask16_from(0b0101010101010101), create__m512i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi8_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_mask_cvtepi32_epi8(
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
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i8_array([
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
        check_array_equality(&result, &[127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi8(create__m128i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]), create__mmask16_from(0b0101010101010101), create__m512i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi8_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_mask_cvtepi32_epi8(
            create__m128i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i8_array([
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            ]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi8(create__m128i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create__mmask16_from(0b0101010101010101), create__m512i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi8_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_mask_cvtepi32_epi8(
            create__m128i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i8_array([
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
            ]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi8(create__m128i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]), create__mmask16_from(0b0101010101010101), create__m512i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi8_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_mask_cvtepi32_epi8(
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
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i8_array([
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
        check_array_equality(&result, &[-128, 127, -128, -1, -128, 127, -128, -1, -128, 127, -128, -1, -128, 127, -128, -1]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi8(create__m128i_from_i8_array([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]), create__mmask16_from(0b0101010101010101), create__m512i_from_i8_array([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi8_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_asym_min_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_mask_cvtepi32_epi8(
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
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i8_array([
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
        check_array_equality(&result, &[127, -128, 127, -128, 127, -128, 127, -128, 127, -128, 127, -128, 127, -128, 127, -128]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi8(create__m128i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]), create__mmask16_from(0b0101010101010101), create__m512i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi8_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_asym_max_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_mask_cvtepi32_epi8(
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
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i8_array([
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
        check_array_equality(&result, &[-128, 127, -128, 127, -128, 127, -128, 127, -128, 127, -128, 127, -128, 127, -128, 127]).map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_epi8(create__m128i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]), create__mmask16_from(0b0101010101010101), create__m512i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_epi8_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_epi8_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi8_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_maskz_cvtepi32_epi8(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[1, 0, 3, 0, 5, 0, 7, 0, 9, 0, 11, 0, 13, 0, 15, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi8(create__mmask16_from(0b0101010101010101), create__m512i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi8(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi8() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi8_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi8_normal2_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_maskz_cvtepi32_epi8(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i8_array([
                0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4,
                -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1,
                2, -3, 4, -5, 6, -7,
            ]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi8(create__mmask16_from(0b0101010101010101), create__m512i_from_i8_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi8(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi8_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi8_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi8_normal3_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_maskz_cvtepi32_epi8(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i8_array([
                100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64, -92, 8, 108, -48, 52, -104,
                -4, 96, -60, 40, -116, -16, 84, -72, 28, -128, -28, 72, -84, 16, 116, -40, 60, -96, 4, 104, -52, 48,
                -108, -8, 92, -64, 36, -120, -20, 80, -76, 24, 124, -32, 68, -88, 12, 112, -44, 56, -100, 0,
            ]),
        ));
        check_array_equality(&result, &[100, 0, -124, 0, -92, 0, -60, 0, -28, 0, 4, 0, 36, 0, 68, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi8(create__mmask16_from(0b0101010101010101), create__m512i_from_i8_array([100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64, -92, 8, 108, -48, 52, -104, -4, 96, -60, 40, -116, -16, 84, -72, 28, -128, -28, 72, -84, 16, 116, -40, 60, -96, 4, 104, -52, 48, -108, -8, 92, -64, 36, -120, -20, 80, -76, 24, 124, -32, 68, -88, 12, 112, -44, 56, -100, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi8(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi8_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi8_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi8_boundary_min_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_maskz_cvtepi32_epi8(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i8_array([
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
        check_array_equality(&result, &[-128, 0, -128, 0, -128, 0, -128, 0, -128, 0, -128, 0, -128, 0, -128, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi8(create__mmask16_from(0b0101010101010101), create__m512i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi8(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi8_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi8_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi8_boundary_max_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_maskz_cvtepi32_epi8(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i8_array([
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
        check_array_equality(&result, &[127, 0, 127, 0, 127, 0, 127, 0, 127, 0, 127, 0, 127, 0, 127, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi8(create__mmask16_from(0b0101010101010101), create__m512i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi8(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi8_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi8_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi8_boundary_zero_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_maskz_cvtepi32_epi8(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i8_array([
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            ]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi8(create__mmask16_from(0b0101010101010101), create__m512i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi8(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi8_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi8_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi8_boundary_allones_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_maskz_cvtepi32_epi8(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i8_array([
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
            ]),
        ));
        check_array_equality(&result, &[-1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi8(create__mmask16_from(0b0101010101010101), create__m512i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi8(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi8_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi8_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_maskz_cvtepi32_epi8_boundary_mixed_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm512_maskz_cvtepi32_epi8(
            create__mmask16_from(0b0101010101010101),
            create__m512i_from_i8_array([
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
        check_array_equality(&result, &[-128, 0, -128, 0, -128, 0, -128, 0, -128, 0, -128, 0, -128, 0, -128, 0]).map_err(|e| crate::cpu::with_call(e, "_mm512_maskz_cvtepi32_epi8(create__mmask16_from(0b0101010101010101), create__m512i_from_i8_array([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm512_maskz_cvtepi32_epi8(create_random__mmask16(), create_random__m512i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_maskz_cvtepi32_epi8_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_maskz_cvtepi32_epi8_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cvtepi32_epi8_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_cvtepi32_epi8(create__m256i_from_i32_array([
            1, 2, 3, 4, 5, 6, 7, 8,
        ])));
        check_array_equality(&result, &[1, 2, 3, 4, 5, 6, 7, 8, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_cvtepi32_epi8(create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtepi32_epi8(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cvtepi32_epi8() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cvtepi32_epi8_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cvtepi32_epi8_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_cvtepi32_epi8(create__m256i_from_i8_array([
            0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6,
            -7,
        ])));
        check_array_equality(&result, &[0, 4, 0, 4, 0, 4, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_cvtepi32_epi8(create__m256i_from_i8_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtepi32_epi8(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cvtepi32_epi8_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cvtepi32_epi8_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cvtepi32_epi8_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_cvtepi32_epi8(create__m256i_from_i8_array([
            100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64, -92, 8, 108, -48, 52, -104, -4,
            96, -60, 40, -116, -16, 84, -72, 28, -128,
        ])));
        check_array_equality(&result, &[100, -12, -124, 20, -92, 52, -60, 84, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_cvtepi32_epi8(create__m256i_from_i8_array([100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64, -92, 8, 108, -48, 52, -104, -4, 96, -60, 40, -116, -16, 84, -72, 28, -128]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtepi32_epi8(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cvtepi32_epi8_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cvtepi32_epi8_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cvtepi32_epi8_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_cvtepi32_epi8(create__m256i_from_i8_array([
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
        ])));
        check_array_equality(&result, &[-128, -128, -128, -128, -128, -128, -128, -128, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_cvtepi32_epi8(create__m256i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtepi32_epi8(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cvtepi32_epi8_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cvtepi32_epi8_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cvtepi32_epi8_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_cvtepi32_epi8(create__m256i_from_i8_array([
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
        ])));
        check_array_equality(&result, &[127, 127, 127, 127, 127, 127, 127, 127, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_cvtepi32_epi8(create__m256i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtepi32_epi8(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cvtepi32_epi8_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cvtepi32_epi8_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cvtepi32_epi8_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_cvtepi32_epi8(create__m256i_from_i8_array([
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ])));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_cvtepi32_epi8(create__m256i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtepi32_epi8(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cvtepi32_epi8_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cvtepi32_epi8_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cvtepi32_epi8_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_cvtepi32_epi8(create__m256i_from_i8_array([
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
            -1, -1, -1, -1, -1,
        ])));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_cvtepi32_epi8(create__m256i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtepi32_epi8(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cvtepi32_epi8_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cvtepi32_epi8_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_cvtepi32_epi8_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_cvtepi32_epi8(create__m256i_from_i8_array([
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
        ])));
        check_array_equality(&result, &[-128, -128, -128, -128, -128, -128, -128, -128, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_cvtepi32_epi8(create__m256i_from_i8_array([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtepi32_epi8(create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_cvtepi32_epi8_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_cvtepi32_epi8_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_mask_cvtepi32_epi8(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([5, 6, 7, 8, 9, 10, 11, 12]),
        ));
        check_array_equality(&result, &[5, 0, 7, 0, 9, 0, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi8(create__m128i_from_i32_array([1, 2, 3, 4]), create__mmask8_from(0b01010101), create__m256i_from_i32_array([5, 6, 7, 8, 9, 10, 11, 12]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi8() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi8_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_mask_cvtepi32_epi8(
            create__m128i_from_i8_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i8_array([
                10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14,
                5, 16, 3,
            ]),
        ));
        check_array_equality(&result, &[10, -1, 10, -3, 10, -5, 10, -7, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi8(create__m128i_from_i8_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]), create__mmask8_from(0b01010101), create__m256i_from_i8_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi8_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_mask_cvtepi32_epi8(
            create__m128i_from_i8_array([
                100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64,
            ]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i8_array([
                110, -46, 54, -102, -2, 98, -58, 42, -114, -14, 86, -70, 30, -126, -26, 74, -82, 18, 118, -38, 62, -94,
                6, 106, -50, 50, -106, -6, 94, -62, 38, -118,
            ]),
        ));
        check_array_equality(&result, &[110, -56, -114, -112, -82, 88, -50, 32, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi8(create__m128i_from_i8_array([100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64]), create__mmask8_from(0b01010101), create__m256i_from_i8_array([110, -46, 54, -102, -2, 98, -58, 42, -114, -14, 86, -70, 30, -126, -26, 74, -82, 18, 118, -38, 62, -94, 6, 106, -50, 50, -106, -6, 94, -62, 38, -118]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi8_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_mask_cvtepi32_epi8(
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
            create__mmask8_from(0b01010101),
            create__m256i_from_i8_array([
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
        check_array_equality(&result, &[-128, -128, -128, -128, -128, -128, -128, -128, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi8(create__m128i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]), create__mmask8_from(0b01010101), create__m256i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi8_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_mask_cvtepi32_epi8(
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
            create__mmask8_from(0b01010101),
            create__m256i_from_i8_array([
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
        check_array_equality(&result, &[127, 127, 127, 127, 127, 127, 127, 127, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi8(create__m128i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]), create__mmask8_from(0b01010101), create__m256i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi8_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_mask_cvtepi32_epi8(
            create__m128i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i8_array([
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            ]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi8(create__m128i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create__mmask8_from(0b01010101), create__m256i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi8_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_mask_cvtepi32_epi8(
            create__m128i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
            create__mmask8_from(0b01010101),
            create__m256i_from_i8_array([
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
                -1, -1, -1, -1, -1, -1,
            ]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi8(create__m128i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]), create__mmask8_from(0b01010101), create__m256i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi8_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_mask_cvtepi32_epi8(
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
            create__mmask8_from(0b01010101),
            create__m256i_from_i8_array([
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
        check_array_equality(&result, &[-128, 127, -128, -1, -128, 127, -128, -1, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi8(create__m128i_from_i8_array([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]), create__mmask8_from(0b01010101), create__m256i_from_i8_array([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi8_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_mask_cvtepi32_epi8(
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
            create__mmask8_from(0b01010101),
            create__m256i_from_i8_array([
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
        check_array_equality(&result, &[127, -128, 127, -128, 127, -128, 127, -128, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi8(create__m128i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]), create__mmask8_from(0b01010101), create__m256i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi8_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_mask_cvtepi32_epi8(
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
            create__mmask8_from(0b01010101),
            create__m256i_from_i8_array([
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
        check_array_equality(&result, &[-128, 127, -128, 127, -128, 127, -128, 127, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_epi8(create__m128i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]), create__mmask8_from(0b01010101), create__m256i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_epi8_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_epi8_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi8_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_maskz_cvtepi32_epi8(
            create__mmask8_from(0b01010101),
            create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[1, 0, 3, 0, 5, 0, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi8(create__mmask8_from(0b01010101), create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi8(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi8() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi8_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi8_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_maskz_cvtepi32_epi8(
            create__mmask8_from(0b01010101),
            create__m256i_from_i8_array([
                0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4,
                -5, 6, -7,
            ]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi8(create__mmask8_from(0b01010101), create__m256i_from_i8_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi8(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi8_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi8_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi8_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_maskz_cvtepi32_epi8(
            create__mmask8_from(0b01010101),
            create__m256i_from_i8_array([
                100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64, -92, 8, 108, -48, 52, -104,
                -4, 96, -60, 40, -116, -16, 84, -72, 28, -128,
            ]),
        ));
        check_array_equality(&result, &[100, 0, -124, 0, -92, 0, -60, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi8(create__mmask8_from(0b01010101), create__m256i_from_i8_array([100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64, -92, 8, 108, -48, 52, -104, -4, 96, -60, 40, -116, -16, 84, -72, 28, -128]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi8(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi8_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi8_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi8_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_maskz_cvtepi32_epi8(
            create__mmask8_from(0b01010101),
            create__m256i_from_i8_array([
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
        check_array_equality(&result, &[-128, 0, -128, 0, -128, 0, -128, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi8(create__mmask8_from(0b01010101), create__m256i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi8(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi8_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi8_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi8_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_maskz_cvtepi32_epi8(
            create__mmask8_from(0b01010101),
            create__m256i_from_i8_array([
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
        check_array_equality(&result, &[127, 0, 127, 0, 127, 0, 127, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi8(create__mmask8_from(0b01010101), create__m256i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi8(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi8_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi8_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi8_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_maskz_cvtepi32_epi8(
            create__mmask8_from(0b01010101),
            create__m256i_from_i8_array([
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            ]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi8(create__mmask8_from(0b01010101), create__m256i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi8(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi8_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi8_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi8_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_maskz_cvtepi32_epi8(
            create__mmask8_from(0b01010101),
            create__m256i_from_i8_array([
                -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
                -1, -1, -1, -1, -1, -1,
            ]),
        ));
        check_array_equality(&result, &[-1, 0, -1, 0, -1, 0, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi8(create__mmask8_from(0b01010101), create__m256i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi8(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi8_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi8_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_maskz_cvtepi32_epi8_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm256_maskz_cvtepi32_epi8(
            create__mmask8_from(0b01010101),
            create__m256i_from_i8_array([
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
        check_array_equality(&result, &[-128, 0, -128, 0, -128, 0, -128, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm256_maskz_cvtepi32_epi8(create__mmask8_from(0b01010101), create__m256i_from_i8_array([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_maskz_cvtepi32_epi8(create_random__mmask8(), create_random__m256i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_maskz_cvtepi32_epi8_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_maskz_cvtepi32_epi8_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cvtepi32_epi8_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_cvtepi32_epi8(create__m128i_from_i32_array([1, 2, 3, 4])));
        check_array_equality(&result, &[1, 2, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
            .map_err(|e| crate::cpu::with_call(e, "_mm_cvtepi32_epi8(create__m128i_from_i32_array([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvtepi32_epi8(create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cvtepi32_epi8() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cvtepi32_epi8_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cvtepi32_epi8_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_cvtepi32_epi8(create__m128i_from_i8_array([
            0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7,
        ])));
        check_array_equality(&result, &[0, 4, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_cvtepi32_epi8(create__m128i_from_i8_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvtepi32_epi8(create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cvtepi32_epi8_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cvtepi32_epi8_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cvtepi32_epi8_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_cvtepi32_epi8(create__m128i_from_i8_array([
            100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64,
        ])));
        check_array_equality(&result, &[100, -12, -124, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_cvtepi32_epi8(create__m128i_from_i8_array([100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvtepi32_epi8(create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cvtepi32_epi8_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cvtepi32_epi8_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cvtepi32_epi8_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_cvtepi32_epi8(create__m128i_from_i8_array([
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
        ])));
        check_array_equality(&result, &[-128, -128, -128, -128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_cvtepi32_epi8(create__m128i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvtepi32_epi8(create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cvtepi32_epi8_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cvtepi32_epi8_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cvtepi32_epi8_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_cvtepi32_epi8(create__m128i_from_i8_array([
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
        ])));
        check_array_equality(&result, &[127, 127, 127, 127, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_cvtepi32_epi8(create__m128i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvtepi32_epi8(create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cvtepi32_epi8_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cvtepi32_epi8_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cvtepi32_epi8_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_cvtepi32_epi8(create__m128i_from_i8_array([
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ])));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_cvtepi32_epi8(create__m128i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvtepi32_epi8(create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cvtepi32_epi8_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cvtepi32_epi8_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cvtepi32_epi8_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_cvtepi32_epi8(create__m128i_from_i8_array([
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        ])));
        check_array_equality(&result, &[-1, -1, -1, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_cvtepi32_epi8(create__m128i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvtepi32_epi8(create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cvtepi32_epi8_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cvtepi32_epi8_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_cvtepi32_epi8_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_cvtepi32_epi8(create__m128i_from_i8_array([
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
        ])));
        check_array_equality(&result, &[-128, -128, -128, -128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_cvtepi32_epi8(create__m128i_from_i8_array([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_cvtepi32_epi8(create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_cvtepi32_epi8_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_cvtepi32_epi8_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi8_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_mask_cvtepi32_epi8(
            create__m128i_from_i32_array([1, 2, 3, 4]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[5, 0, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi8(create__m128i_from_i32_array([1, 2, 3, 4]), create__mmask8_from(0b01010101), create__m128i_from_i32_array([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi8() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi8_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi8_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_mask_cvtepi32_epi8(
            create__m128i_from_i8_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i8_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]),
        ));
        check_array_equality(&result, &[10, -1, 10, -3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi8(create__m128i_from_i8_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]), create__mmask8_from(0b01010101), create__m128i_from_i8_array([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi8_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi8_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi8_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_mask_cvtepi32_epi8(
            create__m128i_from_i8_array([
                100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64,
            ]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i8_array([
                110, -46, 54, -102, -2, 98, -58, 42, -114, -14, 86, -70, 30, -126, -26, 74,
            ]),
        ));
        check_array_equality(&result, &[110, -56, -114, -112, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi8(create__m128i_from_i8_array([100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64]), create__mmask8_from(0b01010101), create__m128i_from_i8_array([110, -46, 54, -102, -2, 98, -58, 42, -114, -14, 86, -70, 30, -126, -26, 74]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi8_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi8_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi8_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_mask_cvtepi32_epi8(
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
            create__mmask8_from(0b01010101),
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
        check_array_equality(&result, &[-128, -128, -128, -128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi8(create__m128i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]), create__mmask8_from(0b01010101), create__m128i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi8_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi8_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi8_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_mask_cvtepi32_epi8(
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
            create__mmask8_from(0b01010101),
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
        check_array_equality(&result, &[127, 127, 127, 127, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi8(create__m128i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]), create__mmask8_from(0b01010101), create__m128i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi8_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi8_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi8_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_mask_cvtepi32_epi8(
            create__m128i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi8(create__m128i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create__mmask8_from(0b01010101), create__m128i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi8_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi8_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi8_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_mask_cvtepi32_epi8(
            create__m128i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
            create__mmask8_from(0b01010101),
            create__m128i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi8(create__m128i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]), create__mmask8_from(0b01010101), create__m128i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi8_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi8_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi8_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_mask_cvtepi32_epi8(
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
            create__mmask8_from(0b01010101),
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
        check_array_equality(&result, &[-128, 127, -128, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi8(create__m128i_from_i8_array([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]), create__mmask8_from(0b01010101), create__m128i_from_i8_array([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi8_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi8_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi8_asym_min_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_mask_cvtepi32_epi8(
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
            create__mmask8_from(0b01010101),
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
        check_array_equality(&result, &[127, -128, 127, -128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi8(create__m128i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]), create__mmask8_from(0b01010101), create__m128i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi8_asym_min_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi8_asym_min_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_epi8_asym_max_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_mask_cvtepi32_epi8(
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
            create__mmask8_from(0b01010101),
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
        check_array_equality(&result, &[-128, 127, -128, 127, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_epi8(create__m128i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]), create__mmask8_from(0b01010101), create__m128i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_mask_cvtepi32_epi8(create_random__m128i(), create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_epi8_asym_max_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_epi8_asym_max_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi8_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_maskz_cvtepi32_epi8(
            create__mmask8_from(0b01010101),
            create__m128i_from_i32_array([1, 2, 3, 4]),
        ));
        check_array_equality(&result, &[1, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm_maskz_cvtepi32_epi8(create__mmask8_from(0b01010101), create__m128i_from_i32_array([1, 2, 3, 4]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi8(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi8() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi8_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi8_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_maskz_cvtepi32_epi8(
            create__mmask8_from(0b01010101),
            create__m128i_from_i8_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi8(create__mmask8_from(0b01010101), create__m128i_from_i8_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi8(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi8_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi8_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi8_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_maskz_cvtepi32_epi8(
            create__mmask8_from(0b01010101),
            create__m128i_from_i8_array([
                100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64,
            ]),
        ));
        check_array_equality(&result, &[100, 0, -124, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi8(create__mmask8_from(0b01010101), create__m128i_from_i8_array([100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi8(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi8_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi8_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi8_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_maskz_cvtepi32_epi8(
            create__mmask8_from(0b01010101),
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
        check_array_equality(&result, &[-128, 0, -128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi8(create__mmask8_from(0b01010101), create__m128i_from_i8_array([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi8(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi8_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi8_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi8_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_maskz_cvtepi32_epi8(
            create__mmask8_from(0b01010101),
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
        check_array_equality(&result, &[127, 0, 127, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi8(create__mmask8_from(0b01010101), create__m128i_from_i8_array([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi8(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi8_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi8_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi8_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_maskz_cvtepi32_epi8(
            create__mmask8_from(0b01010101),
            create__m128i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi8(create__mmask8_from(0b01010101), create__m128i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi8(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi8_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi8_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi8_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_maskz_cvtepi32_epi8(
            create__mmask8_from(0b01010101),
            create__m128i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[-1, 0, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi8(create__mmask8_from(0b01010101), create__m128i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi8(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi8_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi8_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_maskz_cvtepi32_epi8_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let result = unpack__m128i_to_i8_array(_mm_maskz_cvtepi32_epi8(
            create__mmask8_from(0b01010101),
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
        check_array_equality(&result, &[-128, 0, -128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "_mm_maskz_cvtepi32_epi8(create__mmask8_from(0b01010101), create__m128i_from_i8_array([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm_maskz_cvtepi32_epi8(create_random__mmask8(), create_random__m128i());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_maskz_cvtepi32_epi8_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_maskz_cvtepi32_epi8_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask16_from(0b0101010101010101);
        let a = create__m512i_from_i32_array([2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17]);
        _mm512_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                2, 1, 4, 1, 6, 1, 8, 1, 10, 1, 12, 1, 14, 1, 16, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask16_from(0b0101010101010101);
        let a = create__m512i_from_i16_array([
            0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6,
            -7,
        ]);
        _mm512_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                0, 1, 4, 1, 0, 1, 4, 1, 0, 1, 4, 1, 0, 1, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask16_from(0b0101010101010101);
        let a = create__m512i_from_i16_array([
            100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600, 1700, 1800, 1900,
            2000, 2100, 2200, 2300, 2400, 2500, 2600, 2700, 2800, 2900, 3000, 3100, 3200,
        ]);
        _mm512_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                100, 1, 500, 1, 900, 1, 1300, 1, 1700, 1, 2100, 1, 2500, 1, 2900, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask16_from(0b0101010101010101);
        let a = create__m512i_from_i16_array([
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
        ]);
        _mm512_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                -32768, 1, -32768, 1, -32768, 1, -32768, 1, -32768, 1, -32768, 1, -32768, 1, -32768, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask16_from(0b0101010101010101);
        let a = create__m512i_from_i16_array([
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
        ]);
        _mm512_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                32767, 1, 32767, 1, 32767, 1, 32767, 1, 32767, 1, 32767, 1, 32767, 1, 32767, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask16_from(0b0101010101010101);
        let a = create__m512i_from_i16_array([
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ]);
        _mm512_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask16_from(0b0101010101010101);
        let a = create__m512i_from_i16_array([
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
            -1, -1, -1, -1, -1,
        ]);
        _mm512_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                -1, 1, -1, 1, -1, 1, -1, 1, -1, 1, -1, 1, -1, 1, -1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask16_from(0b0101010101010101);
        let a = create__m512i_from_i16_array([
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
        ]);
        _mm512_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                -32768, 1, -32768, 1, -32768, 1, -32768, 1, -32768, 1, -32768, 1, -32768, 1, -32768, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm512_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi16_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m256i_from_i32_array([2, 3, 4, 5, 6, 7, 8, 9]);
        _mm256_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                2, 1, 4, 1, 6, 1, 8, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m256i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]);
        _mm256_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                0, 1, 4, 1, 0, 1, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m256i_from_i16_array([
            100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600,
        ]);
        _mm256_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                100, 1, 500, 1, 900, 1, 1300, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m256i_from_i16_array([
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
        ]);
        _mm256_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                -32768, 1, -32768, 1, -32768, 1, -32768, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m256i_from_i16_array([
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
        ]);
        _mm256_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                32767, 1, 32767, 1, 32767, 1, 32767, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m256i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        _mm256_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                0, 1, 0, 1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m256i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        _mm256_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                -1, 1, -1, 1, -1, 1, -1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m256i_from_i16_array([
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
            i16::MIN,
            i16::MAX,
            0,
            -1,
        ]);
        _mm256_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                -32768, 1, -32768, 1, -32768, 1, -32768, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1,
            ],
        )
        .map_err(|e| {
            crate::cpu::with_call(
                e,
                "_mm256_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)",
            )
        })?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi16_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m128i_from_i32_array([2, 3, 4, 5]);
        _mm_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                2, 1, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m128i_from_i16_array([0, -1, 2, -3, 4, -5, 6, -7]);
        _mm_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                0, 1, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m128i_from_i16_array([100, 200, 300, 400, 500, 600, 700, 800]);
        _mm_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                100, 1, 500, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m128i_from_i16_array([
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
            i16::MIN,
        ]);
        _mm_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                -32768, 1, -32768, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m128i_from_i16_array([
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
            i16::MAX,
        ]);
        _mm_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                32767, 1, 32767, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m128i_from_i16_array([0, 0, 0, 0, 0, 0, 0, 0]);
        _mm_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m128i_from_i16_array([-1, -1, -1, -1, -1, -1, -1, -1]);
        _mm_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                -1, 1, -1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i16; 32]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m128i_from_i16_array([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]);
        _mm_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i16; 32]>());
        check_array_equality(
            &result,
            &[
                -32768, 1, -32768, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_storeu_epi16(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_storeu_epi16_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask16_from(0b0101010101010101);
        let a = create__m512i_from_i32_array([2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17]);
        _mm512_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                2, 1, 4, 1, 6, 1, 8, 1, 10, 1, 12, 1, 14, 1, 16, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask16_from(0b0101010101010101);
        let a = create__m512i_from_i8_array([
            0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6,
            -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4,
            -5, 6, -7,
        ]);
        _mm512_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask16_from(0b0101010101010101);
        let a = create__m512i_from_i8_array([
            100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64, -92, 8, 108, -48, 52, -104, -4,
            96, -60, 40, -116, -16, 84, -72, 28, -128, -28, 72, -84, 16, 116, -40, 60, -96, 4, 104, -52, 48, -108, -8,
            92, -64, 36, -120, -20, 80, -76, 24, 124, -32, 68, -88, 12, 112, -44, 56, -100, 0,
        ]);
        _mm512_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                100, 1, -124, 1, -92, 1, -60, 1, -28, 1, 4, 1, 36, 1, 68, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask16_from(0b0101010101010101);
        let a = create__m512i_from_i8_array([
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
        ]);
        _mm512_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                -128, 1, -128, 1, -128, 1, -128, 1, -128, 1, -128, 1, -128, 1, -128, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask16_from(0b0101010101010101);
        let a = create__m512i_from_i8_array([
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
        ]);
        _mm512_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                127, 1, 127, 1, 127, 1, 127, 1, 127, 1, 127, 1, 127, 1, 127, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask16_from(0b0101010101010101);
        let a = create__m512i_from_i8_array([
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ]);
        _mm512_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask16_from(0b0101010101010101);
        let a = create__m512i_from_i8_array([
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        ]);
        _mm512_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                -1, 1, -1, 1, -1, 1, -1, 1, -1, 1, -1, 1, -1, 1, -1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask16_from(0b0101010101010101);
        let a = create__m512i_from_i8_array([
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
        ]);
        _mm512_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                -128, 1, -128, 1, -128, 1, -128, 1, -128, 1, -128, 1, -128, 1, -128, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm512_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm512_mask_cvtepi32_storeu_epi8_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m256i_from_i32_array([2, 3, 4, 5, 6, 7, 8, 9]);
        _mm256_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                2, 1, 4, 1, 6, 1, 8, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m256i_from_i8_array([
            0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6,
            -7,
        ]);
        _mm256_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                0, 1, 0, 1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m256i_from_i8_array([
            100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64, -92, 8, 108, -48, 52, -104, -4,
            96, -60, 40, -116, -16, 84, -72, 28, -128,
        ]);
        _mm256_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                100, 1, -124, 1, -92, 1, -60, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m256i_from_i8_array([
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
        ]);
        _mm256_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                -128, 1, -128, 1, -128, 1, -128, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m256i_from_i8_array([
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
        ]);
        _mm256_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                127, 1, 127, 1, 127, 1, 127, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m256i_from_i8_array([
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ]);
        _mm256_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                0, 1, 0, 1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m256i_from_i8_array([
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
            -1, -1, -1, -1, -1,
        ]);
        _mm256_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                -1, 1, -1, 1, -1, 1, -1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m256i_from_i8_array([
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
        ]);
        _mm256_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                -128, 1, -128, 1, -128, 1, -128, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm256_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm256_mask_cvtepi32_storeu_epi8_boundary_mixed_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m128i_from_i32_array([2, 3, 4, 5]);
        _mm_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                2, 1, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_normal2_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m128i_from_i8_array([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]);
        _mm_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_normal2() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_normal2_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_normal3_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m128i_from_i8_array([
            100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64,
        ]);
        _mm_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                100, 1, -124, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_normal3() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_normal3_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_boundary_min_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m128i_from_i8_array([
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
        ]);
        _mm_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                -128, 1, -128, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_boundary_min() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_boundary_min_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_boundary_max_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m128i_from_i8_array([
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
        ]);
        _mm_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                127, 1, 127, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_boundary_max() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_boundary_max_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_boundary_zero_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m128i_from_i8_array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        _mm_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_boundary_zero() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_boundary_zero_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_boundary_allones_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m128i_from_i8_array([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]);
        _mm_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                -1, 1, -1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_boundary_allones() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_boundary_allones_impl() }
}

#[target_feature(enable = "avx512f")]
fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_boundary_mixed_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    if !(std::arch::is_x86_feature_detected!("avx512vl")) {
        return Ok(Verdict::Skipped("avx512vl not present"));
    }
    unsafe {
        let mut ptr_mem_addr = crate::cpu::common::Aligned64([1i8; 64]);
        let k = create__mmask8_from(0b01010101);
        let a = create__m128i_from_i8_array([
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
        ]);
        _mm_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a);
        let _ = core::hint::black_box(&mut ptr_mem_addr);
        let result = core::ptr::read(ptr_mem_addr.0.as_ptr().cast::<[i8; 64]>());
        check_array_equality(
            &result,
            &[
                -128, 1, -128, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        )
        .map_err(|e| crate::cpu::with_call(e, "_mm_mask_cvtepi32_storeu_epi8(ptr_mem_addr.0.as_mut_ptr(), k, a)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_boundary_mixed() -> Result<Verdict, String> {
    unsafe { test_x86_avx512f_mm_mask_cvtepi32_storeu_epi8_boundary_mixed_impl() }
}
