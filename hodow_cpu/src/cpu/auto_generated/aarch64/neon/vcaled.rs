use std::arch::aarch64::*;

#[allow(unused_imports)]
use crate::cpu::Verdict;
#[allow(unused_imports)]
use crate::cpu::common::arm::*;
#[allow(unused_imports)]
use crate::cpu::common::sve::*;
#[allow(unused_imports)]
use crate::cpu::common::{check_array_equality, check_float_array_equality, check_float_equality, check_int_equality};

pub(super) fn test_aarch64_neon_vcaled_f64() -> Result<Verdict, String> {
    unsafe {
        let result = vcaled_f64(1.0f64, 2.0f64);
        check_int_equality(result, 18446744073709551615)
            .map_err(|e| crate::cpu::with_call(e, "vcaled_f64(1.0f64, 2.0f64)"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vcaled_f64(rand::random::<f64>(), rand::random::<f64>());
        });
        Ok(Verdict::Checked)
    }
}
