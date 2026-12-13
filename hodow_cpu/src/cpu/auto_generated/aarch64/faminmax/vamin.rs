use std::arch::aarch64::*;

#[allow(unused_imports)]
use crate::cpu::Verdict;
#[allow(unused_imports)]
use crate::cpu::common::arm::*;
#[allow(unused_imports)]
use crate::cpu::common::sve::*;
#[allow(unused_imports)]
use crate::cpu::common::{check_array_equality, check_float_array_equality, check_float_equality, check_int_equality};

pub(super) fn test_aarch64_faminmax_vamin_f32() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float32x2_t_to_f32_array(vamin_f32(
            create_float32x2_t_from([1.0, 2.0]),
            create_float32x2_t_from([3.0, 4.0]),
        ));

        crate::cpu::fuzz(&mut || {
            let _ = vamin_f32(create_random_float32x2_t(), create_random_float32x2_t());
        });
        Ok(Verdict::Unverified(Some(format!("{result:?}"))))
    }
}
