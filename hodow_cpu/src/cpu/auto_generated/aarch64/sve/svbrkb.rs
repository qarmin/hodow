use std::arch::aarch64::*;

#[allow(unused_imports)]
use crate::cpu::Verdict;
#[allow(unused_imports)]
use crate::cpu::common::arm::*;
#[allow(unused_imports)]
use crate::cpu::common::sve::*;
#[allow(unused_imports)]
use crate::cpu::common::{check_array_equality, check_float_array_equality, check_float_equality, check_int_equality};

#[target_feature(enable = "sve")]
fn test_aarch64_sve_svbrkb_b_m_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_svbool_t_to_i32_array(svbrkb_b_m(create_svbool_t(), create_svbool_t(), create_svbool_t()));
        check_array_equality(&result, &[0]).map_err(|e| {
            crate::cpu::with_call(e, "svbrkb_b_m(create_svbool_t(), create_svbool_t(), create_svbool_t())")
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = svbrkb_b_m(create_svbool_t(), create_svbool_t(), create_svbool_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve_svbrkb_b_m() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve_svbrkb_b_m_impl() }
}

#[target_feature(enable = "sve")]
fn test_aarch64_sve_svbrkb_b_z_impl() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_svbool_t_to_i32_array(svbrkb_b_z(create_svbool_t(), create_svbool_t()));
        check_array_equality(&result, &[0])
            .map_err(|e| crate::cpu::with_call(e, "svbrkb_b_z(create_svbool_t(), create_svbool_t())"))?;

        crate::cpu::fuzz(&mut || {
            let _ = svbrkb_b_z(create_svbool_t(), create_svbool_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_sve_svbrkb_b_z() -> Result<Verdict, String> {
    unsafe { test_aarch64_sve_svbrkb_b_z_impl() }
}
