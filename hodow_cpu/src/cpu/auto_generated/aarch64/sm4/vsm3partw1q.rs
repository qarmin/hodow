use std::arch::aarch64::*;

#[allow(unused_imports)]
use crate::cpu::Verdict;
#[allow(unused_imports)]
use crate::cpu::common::arm::*;
#[allow(unused_imports)]
use crate::cpu::common::sve::*;
#[allow(unused_imports)]
use crate::cpu::common::{check_array_equality, check_float_array_equality, check_float_equality, check_int_equality};

pub(super) fn test_aarch64_sm4_vsm3partw1q_u32() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vsm3partw1q_u32(
            create_uint32x4_t_from([1, 2, 3, 4]),
            create_uint32x4_t_from([5, 6, 7, 8]),
            create_uint32x4_t_from([9, 10, 11, 12]),
        ));
        check_array_equality(&result, &[2181497478, 3255272134, 33817351, 2785288206]).map_err(|e| crate::cpu::with_call(e, "vsm3partw1q_u32(create_uint32x4_t_from([1, 2, 3, 4]), create_uint32x4_t_from([5, 6, 7, 8]), create_uint32x4_t_from([9, 10, 11, 12]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsm3partw1q_u32(
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}
