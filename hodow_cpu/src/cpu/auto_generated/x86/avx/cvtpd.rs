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
fn test_x86_avx_mm256_cvtpd_ps_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128_to_f32_array(_mm256_cvtpd_ps(create__m256d_from([1.0, 2.0, 3.0, 4.0])));
        check_float_array_equality(&result, &[1.0, 2.0, 3.0, 4.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm256_cvtpd_ps(create__m256d_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtpd_ps(create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx_mm256_cvtpd_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx_mm256_cvtpd_ps_impl() }
}

#[target_feature(enable = "avx")]
fn test_x86_avx_mm256_cvtpd_epi32_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack__m128i_to_i32_array(_mm256_cvtpd_epi32(create__m256d_from([1.0, 2.0, 3.0, 4.0])));
        check_array_equality(&result, &[1, 2, 3, 4])
            .map_err(|e| crate::cpu::with_call(e, "_mm256_cvtpd_epi32(create__m256d_from([1.0, 2.0, 3.0, 4.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = _mm256_cvtpd_epi32(create_random__m256d());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx_mm256_cvtpd_epi32() -> Result<Verdict, String> {
    unsafe { test_x86_avx_mm256_cvtpd_epi32_impl() }
}
