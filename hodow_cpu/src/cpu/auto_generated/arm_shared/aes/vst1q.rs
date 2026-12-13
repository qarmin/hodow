#[cfg(target_arch = "aarch64")]
use std::arch::aarch64::*;
#[cfg(target_arch = "arm")]
use std::arch::arm::*;

#[allow(unused_imports)]
use crate::cpu::Verdict;
#[allow(unused_imports)]
use crate::cpu::common::arm::*;
#[allow(unused_imports)]
use crate::cpu::common::{check_array_equality, check_float_array_equality, check_float_equality, check_int_equality};

pub(super) fn test_arm_shared_aes_vst1q_lane_p64() -> Result<Verdict, String> {
    unsafe {
        let mut ptr_a = crate::cpu::common::Aligned64([1u64; 64]);
        let b = create_poly64x2_t_from([2, 3]);
        vst1q_lane_p64::<0>(ptr_a.0.as_mut_ptr(), b);
        let _ = core::hint::black_box(&mut ptr_a);
        let result = core::ptr::read(ptr_a.0.as_ptr().cast::<[u64; 8]>());
        check_array_equality(&result, &[2, 1, 1, 1, 1, 1, 1, 1])
            .map_err(|e| crate::cpu::with_call(e, "vst1q_lane_p64::<0>(ptr_a.0.as_mut_ptr(), b)"))?;
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_aes_vst1q_lane_p64_imm_1() -> Result<Verdict, String> {
    unsafe {
        let mut ptr_a = crate::cpu::common::Aligned64([1u64; 64]);
        let b = create_poly64x2_t_from([2, 3]);
        vst1q_lane_p64::<1>(ptr_a.0.as_mut_ptr(), b);
        let _ = core::hint::black_box(&mut ptr_a);
        let result = core::ptr::read(ptr_a.0.as_ptr().cast::<[u64; 8]>());
        check_array_equality(&result, &[3, 1, 1, 1, 1, 1, 1, 1])
            .map_err(|e| crate::cpu::with_call(e, "vst1q_lane_p64::<1>(ptr_a.0.as_mut_ptr(), b)"))?;
        Ok(Verdict::Checked)
    }
}
