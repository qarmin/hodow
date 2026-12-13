use std::arch::powerpc::*;

#[allow(unused_imports)]
use crate::cpu::Verdict;
#[allow(unused_imports)]
use crate::cpu::common::{check_array_equality, check_float_array_equality, check_float_equality, check_int_equality};

pub(super) fn test_powerpc_altivec_vec_msum() -> Result<Verdict, String> {
    unsafe {
        vec_msum(0 /* T */, 0 /* B */, 0 /* U */);

        crate::cpu::fuzz(&mut || {
            vec_msum(0 /* T */, 0 /* B */, 0 /* U */);
        });
        Ok(Verdict::Unverified(None))
    }
}
