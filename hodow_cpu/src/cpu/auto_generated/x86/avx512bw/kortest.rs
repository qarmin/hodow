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

#[target_feature(enable = "avx512bw")]
fn test_x86_avx512bw_kortest_mask32_u8_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__mmask32_from(0x55555555u32);
        let b = create__mmask32_from(0x55555555u32);
        let mut ptr_all_ones = crate::cpu::common::Aligned64([1u8; 64]);
        let ret_value = _kortest_mask32_u8(a, b, ptr_all_ones.0.as_mut_ptr());
        let _ = core::hint::black_box(&mut ptr_all_ones);
        let out_all_ones = core::ptr::read(ptr_all_ones.0.as_ptr().cast::<[u8; 64]>());
        let result = (ret_value, out_all_ones);
        let expected = (
            0,
            [
                0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        );
        check_int_equality(result.0, expected.0)
            .map_err(|e| crate::cpu::with_call(e, "_kortest_mask32_u8(a, b, ptr_all_ones.0.as_mut_ptr())"))?;
        check_array_equality(&result.1, &expected.1)
            .map_err(|e| crate::cpu::with_call(e, "_kortest_mask32_u8(a, b, ptr_all_ones.0.as_mut_ptr())"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512bw_kortest_mask32_u8() -> Result<Verdict, String> {
    unsafe { test_x86_avx512bw_kortest_mask32_u8_impl() }
}

#[target_feature(enable = "avx512bw")]
fn test_x86_avx512bw_kortest_mask64_u8_impl() -> Result<Verdict, String> {
    unsafe {
        let a = create__mmask64_from(0x5555555555555555u64);
        let b = create__mmask64_from(0x5555555555555555u64);
        let mut ptr_all_ones = crate::cpu::common::Aligned64([1u8; 64]);
        let ret_value = _kortest_mask64_u8(a, b, ptr_all_ones.0.as_mut_ptr());
        let _ = core::hint::black_box(&mut ptr_all_ones);
        let out_all_ones = core::ptr::read(ptr_all_ones.0.as_ptr().cast::<[u8; 64]>());
        let result = (ret_value, out_all_ones);
        let expected = (
            0,
            [
                0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            ],
        );
        check_int_equality(result.0, expected.0)
            .map_err(|e| crate::cpu::with_call(e, "_kortest_mask64_u8(a, b, ptr_all_ones.0.as_mut_ptr())"))?;
        check_array_equality(&result.1, &expected.1)
            .map_err(|e| crate::cpu::with_call(e, "_kortest_mask64_u8(a, b, ptr_all_ones.0.as_mut_ptr())"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512bw_kortest_mask64_u8() -> Result<Verdict, String> {
    unsafe { test_x86_avx512bw_kortest_mask64_u8_impl() }
}
