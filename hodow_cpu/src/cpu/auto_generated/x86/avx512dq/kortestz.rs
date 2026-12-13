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

#[target_feature(enable = "avx512dq")]
fn test_x86_avx512dq_kortestz_mask8_u8_impl() -> Result<Verdict, String> {
    unsafe {
        let result = _kortestz_mask8_u8(create__mmask8_from(0b01010101), create__mmask8_from(0b01010101));
        check_int_equality(result, 0).map_err(|e| {
            crate::cpu::with_call(
                e,
                "_kortestz_mask8_u8(create__mmask8_from(0b01010101), create__mmask8_from(0b01010101))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = _kortestz_mask8_u8(create_random__mmask8(), create_random__mmask8());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_x86_avx512dq_kortestz_mask8_u8() -> Result<Verdict, String> {
    unsafe { test_x86_avx512dq_kortestz_mask8_u8_impl() }
}
