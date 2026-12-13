use std::arch::mips::*;

#[allow(unused_imports)]
use crate::cpu::Verdict;
#[allow(unused_imports)]
use crate::cpu::common::{check_array_equality, check_float_array_equality, check_float_equality, check_int_equality};

pub(super) fn test_mips_msa_msa_binsr_b() -> Result<Verdict, String> {
    unsafe {
        let _result = core::hint::black_box(__msa_binsr_b(
            0, /* v16u8 */
            0, /* v16u8 */
            0, /* v16u8 */
        ));

        crate::cpu::fuzz(&mut || {
            let _ = __msa_binsr_b(0 /* v16u8 */, 0 /* v16u8 */, 0 /* v16u8 */);
        });
        Ok(Verdict::Unverified(None))
    }
}

pub(super) fn test_mips_msa_msa_binsr_h() -> Result<Verdict, String> {
    unsafe {
        let _result = core::hint::black_box(__msa_binsr_h(
            0, /* v8u16 */
            0, /* v8u16 */
            0, /* v8u16 */
        ));

        crate::cpu::fuzz(&mut || {
            let _ = __msa_binsr_h(0 /* v8u16 */, 0 /* v8u16 */, 0 /* v8u16 */);
        });
        Ok(Verdict::Unverified(None))
    }
}

pub(super) fn test_mips_msa_msa_binsr_w() -> Result<Verdict, String> {
    unsafe {
        let _result = core::hint::black_box(__msa_binsr_w(
            0, /* v4u32 */
            0, /* v4u32 */
            0, /* v4u32 */
        ));

        crate::cpu::fuzz(&mut || {
            let _ = __msa_binsr_w(0 /* v4u32 */, 0 /* v4u32 */, 0 /* v4u32 */);
        });
        Ok(Verdict::Unverified(None))
    }
}

pub(super) fn test_mips_msa_msa_binsr_d() -> Result<Verdict, String> {
    unsafe {
        let _result = core::hint::black_box(__msa_binsr_d(
            0, /* v2u64 */
            0, /* v2u64 */
            0, /* v2u64 */
        ));

        crate::cpu::fuzz(&mut || {
            let _ = __msa_binsr_d(0 /* v2u64 */, 0 /* v2u64 */, 0 /* v2u64 */);
        });
        Ok(Verdict::Unverified(None))
    }
}
