use std::arch::s390x::*;

#[allow(unused_imports)]
use crate::cpu::Verdict;
#[allow(unused_imports)]
use crate::cpu::common::{check_array_equality, check_float_array_equality, check_float_equality, check_int_equality};

pub(super) fn test_s390x_vector_vec_subec_u128() -> Result<Verdict, String> {
    unsafe {
        let _result = core::hint::black_box(vec_subec_u128(
            0, /* vector_unsigned_char */
            0, /* vector_unsigned_char */
            0, /* vector_unsigned_char */
        ));

        crate::cpu::fuzz(&mut || {
            let _ = vec_subec_u128(
                0, /* vector_unsigned_char */
                0, /* vector_unsigned_char */
                0, /* vector_unsigned_char */
            );
        });
        Ok(Verdict::Unverified(None))
    }
}
