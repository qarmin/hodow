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
fn test_x86_avx_mm256_loadu_pd_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let ptr_mem_addr = crate::cpu::common::Aligned64([1.0f64; 8]);
        let result = unpack__m256d_to_f64_array(_mm256_loadu_pd(ptr_mem_addr.0.as_ptr()));
        check_float_array_equality(&result, &[1.0, 1.0, 1.0, 1.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm256_loadu_pd(ptr_mem_addr.0.as_ptr())"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx_mm256_loadu_pd() -> Result<Verdict, String> {
    unsafe { test_x86_avx_mm256_loadu_pd_impl() }
}

#[target_feature(enable = "avx")]
fn test_x86_avx_mm256_loadu_ps_impl() -> Result<Verdict, String> {
    if cfg!(miri) {
        return Ok(Verdict::Skipped("miri cannot execute this intrinsic"));
    }
    unsafe {
        let ptr_mem_addr = crate::cpu::common::Aligned64([1.0f32; 16]);
        let result = unpack__m256_to_f32_array(_mm256_loadu_ps(ptr_mem_addr.0.as_ptr()));
        check_float_array_equality(&result, &[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0])
            .map_err(|e| crate::cpu::with_call(e, "_mm256_loadu_ps(ptr_mem_addr.0.as_ptr())"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx_mm256_loadu_ps() -> Result<Verdict, String> {
    unsafe { test_x86_avx_mm256_loadu_ps_impl() }
}

#[target_feature(enable = "avx")]
fn test_x86_avx_mm256_loadu_si256_impl() -> Result<Verdict, String> {
    unsafe {
        let ptr_mem_addr = crate::cpu::common::Aligned64([create__m256i_from_i32_array([1, 2, 3, 4, 5, 6, 7, 8]); 2]);
        let result = unpack__m256i_to_i32_array(_mm256_loadu_si256(ptr_mem_addr.0.as_ptr()));
        check_array_equality(&result, &[1, 2, 3, 4, 5, 6, 7, 8])
            .map_err(|e| crate::cpu::with_call(e, "_mm256_loadu_si256(ptr_mem_addr.0.as_ptr())"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx_mm256_loadu_si256() -> Result<Verdict, String> {
    unsafe { test_x86_avx_mm256_loadu_si256_impl() }
}
