use std::arch::loongarch64::*;

#[allow(unused_imports)]
use crate::cpu::Verdict;
#[allow(unused_imports)]
use crate::cpu::common::{check_array_equality, check_float_array_equality, check_float_equality, check_int_equality};

pub(super) fn test_loongarch64_lasx_lasx_xvfrstp_b() -> Result<Verdict, String> {
    unsafe {
        let _result = core::hint::black_box(lasx_xvfrstp_b(
            0, /* m256i */
            0, /* m256i */
            0, /* m256i */
        ));

        crate::cpu::fuzz(&mut || {
            let _ = lasx_xvfrstp_b(0 /* m256i */, 0 /* m256i */, 0 /* m256i */);
        });
        Ok(Verdict::Unverified(None))
    }
}

pub(super) fn test_loongarch64_lasx_lasx_xvfrstp_h() -> Result<Verdict, String> {
    unsafe {
        let _result = core::hint::black_box(lasx_xvfrstp_h(
            0, /* m256i */
            0, /* m256i */
            0, /* m256i */
        ));

        crate::cpu::fuzz(&mut || {
            let _ = lasx_xvfrstp_h(0 /* m256i */, 0 /* m256i */, 0 /* m256i */);
        });
        Ok(Verdict::Unverified(None))
    }
}
