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

pub(super) fn test_arm_shared_neon_vabaq_s16() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vabaq_s16(
            create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
            create_int16x8_t_from([17, 18, 19, 20, 21, 22, 23, 24]),
        ));
        check_array_equality(&result, &[9, 10, 11, 12, 13, 14, 15, 16]).map_err(|e| crate::cpu::with_call(e, "vabaq_s16(create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]), create_int16x8_t_from([17, 18, 19, 20, 21, 22, 23, 24]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s16(
                create_random_int16x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s16_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vabaq_s16(
            create_int16x8_t_from([0, -1, 2, -3, 4, -5, 6, -7]),
            create_int16x8_t_from([10, 9, 12, 7, 14, 5, 16, 3]),
            create_int16x8_t_from([20, 19, 22, 17, 24, 15, 26, 13]),
        ));
        check_array_equality(&result, &[10, 9, 12, 7, 14, 5, 16, 3]).map_err(|e| crate::cpu::with_call(e, "vabaq_s16(create_int16x8_t_from([0, -1, 2, -3, 4, -5, 6, -7]), create_int16x8_t_from([10, 9, 12, 7, 14, 5, 16, 3]), create_int16x8_t_from([20, 19, 22, 17, 24, 15, 26, 13]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s16(
                create_random_int16x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s16_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vabaq_s16(
            create_int16x8_t_from([100, 200, 300, 400, 500, 600, 700, 800]),
            create_int16x8_t_from([110, 210, 310, 410, 510, 610, 710, 810]),
            create_int16x8_t_from([120, 220, 320, 420, 520, 620, 720, 820]),
        ));
        check_array_equality(&result, &[110, 210, 310, 410, 510, 610, 710, 810]).map_err(|e| crate::cpu::with_call(e, "vabaq_s16(create_int16x8_t_from([100, 200, 300, 400, 500, 600, 700, 800]), create_int16x8_t_from([110, 210, 310, 410, 510, 610, 710, 810]), create_int16x8_t_from([120, 220, 320, 420, 520, 620, 720, 820]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s16(
                create_random_int16x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s16_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vabaq_s16(
            create_int16x8_t_from([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
            ]),
            create_int16x8_t_from([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
            ]),
            create_int16x8_t_from([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
            ]),
        ));
        check_array_equality(&result, &[-32768, -32768, -32768, -32768, -32768, -32768, -32768, -32768]).map_err(|e| crate::cpu::with_call(e, "vabaq_s16(create_int16x8_t_from([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create_int16x8_t_from([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create_int16x8_t_from([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s16(
                create_random_int16x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s16_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vabaq_s16(
            create_int16x8_t_from([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
            ]),
            create_int16x8_t_from([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
            ]),
            create_int16x8_t_from([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
            ]),
        ));
        check_array_equality(&result, &[32767, 32767, 32767, 32767, 32767, 32767, 32767, 32767]).map_err(|e| crate::cpu::with_call(e, "vabaq_s16(create_int16x8_t_from([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create_int16x8_t_from([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create_int16x8_t_from([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s16(
                create_random_int16x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s16_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vabaq_s16(
            create_int16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
            create_int16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
            create_int16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vabaq_s16(create_int16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]), create_int16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]), create_int16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s16(
                create_random_int16x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s16_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vabaq_s16(
            create_int16x8_t_from([-1, -1, -1, -1, -1, -1, -1, -1]),
            create_int16x8_t_from([-1, -1, -1, -1, -1, -1, -1, -1]),
            create_int16x8_t_from([-1, -1, -1, -1, -1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vabaq_s16(create_int16x8_t_from([-1, -1, -1, -1, -1, -1, -1, -1]), create_int16x8_t_from([-1, -1, -1, -1, -1, -1, -1, -1]), create_int16x8_t_from([-1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s16(
                create_random_int16x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s16_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vabaq_s16(
            create_int16x8_t_from([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]),
            create_int16x8_t_from([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]),
            create_int16x8_t_from([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]),
        ));
        check_array_equality(&result, &[-32768, 32767, 0, -1, -32768, 32767, 0, -1]).map_err(|e| crate::cpu::with_call(e, "vabaq_s16(create_int16x8_t_from([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]), create_int16x8_t_from([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]), create_int16x8_t_from([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s16(
                create_random_int16x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s16_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vabaq_s16(
            create_int16x8_t_from([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
            ]),
            create_int16x8_t_from([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
            ]),
            create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[-2, -3, -4, -5, -6, -7, -8, -9]).map_err(|e| crate::cpu::with_call(e, "vabaq_s16(create_int16x8_t_from([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create_int16x8_t_from([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s16(
                create_random_int16x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s16_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vabaq_s16(
            create_int16x8_t_from([
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
                i16::MAX,
            ]),
            create_int16x8_t_from([
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
                i16::MIN,
            ]),
            create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[0, 1, 2, 3, 4, 5, 6, 7]).map_err(|e| crate::cpu::with_call(e, "vabaq_s16(create_int16x8_t_from([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create_int16x8_t_from([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s16(
                create_random_int16x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s32() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vabaq_s32(
            create_int32x4_t_from([1, 2, 3, 4]),
            create_int32x4_t_from([5, 6, 7, 8]),
            create_int32x4_t_from([9, 10, 11, 12]),
        ));
        check_array_equality(&result, &[5, 6, 7, 8]).map_err(|e| crate::cpu::with_call(e, "vabaq_s32(create_int32x4_t_from([1, 2, 3, 4]), create_int32x4_t_from([5, 6, 7, 8]), create_int32x4_t_from([9, 10, 11, 12]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s32(
                create_random_int32x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s32_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vabaq_s32(
            create_int32x4_t_from([0, -1, 2, -3]),
            create_int32x4_t_from([10, 9, 12, 7]),
            create_int32x4_t_from([20, 19, 22, 17]),
        ));
        check_array_equality(&result, &[10, 9, 12, 7]).map_err(|e| crate::cpu::with_call(e, "vabaq_s32(create_int32x4_t_from([0, -1, 2, -3]), create_int32x4_t_from([10, 9, 12, 7]), create_int32x4_t_from([20, 19, 22, 17]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s32(
                create_random_int32x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s32_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vabaq_s32(
            create_int32x4_t_from([100, 200, 300, 400]),
            create_int32x4_t_from([110, 210, 310, 410]),
            create_int32x4_t_from([120, 220, 320, 420]),
        ));
        check_array_equality(&result, &[110, 210, 310, 410]).map_err(|e| crate::cpu::with_call(e, "vabaq_s32(create_int32x4_t_from([100, 200, 300, 400]), create_int32x4_t_from([110, 210, 310, 410]), create_int32x4_t_from([120, 220, 320, 420]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s32(
                create_random_int32x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s32_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vabaq_s32(
            create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        ));
        check_array_equality(&result, &[-2147483648, -2147483648, -2147483648, -2147483648]).map_err(|e| crate::cpu::with_call(e, "vabaq_s32(create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s32(
                create_random_int32x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s32_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vabaq_s32(
            create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        ));
        check_array_equality(&result, &[2147483647, 2147483647, 2147483647, 2147483647]).map_err(|e| crate::cpu::with_call(e, "vabaq_s32(create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s32(
                create_random_int32x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s32_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vabaq_s32(
            create_int32x4_t_from([0, 0, 0, 0]),
            create_int32x4_t_from([0, 0, 0, 0]),
            create_int32x4_t_from([0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vabaq_s32(create_int32x4_t_from([0, 0, 0, 0]), create_int32x4_t_from([0, 0, 0, 0]), create_int32x4_t_from([0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s32(
                create_random_int32x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s32_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vabaq_s32(
            create_int32x4_t_from([-1, -1, -1, -1]),
            create_int32x4_t_from([-1, -1, -1, -1]),
            create_int32x4_t_from([-1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vabaq_s32(create_int32x4_t_from([-1, -1, -1, -1]), create_int32x4_t_from([-1, -1, -1, -1]), create_int32x4_t_from([-1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s32(
                create_random_int32x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s32_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vabaq_s32(
            create_int32x4_t_from([i32::MIN, i32::MAX, 0, -1]),
            create_int32x4_t_from([i32::MIN, i32::MAX, 0, -1]),
            create_int32x4_t_from([i32::MIN, i32::MAX, 0, -1]),
        ));
        check_array_equality(&result, &[-2147483648, 2147483647, 0, -1]).map_err(|e| crate::cpu::with_call(e, "vabaq_s32(create_int32x4_t_from([i32::MIN, i32::MAX, 0, -1]), create_int32x4_t_from([i32::MIN, i32::MAX, 0, -1]), create_int32x4_t_from([i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s32(
                create_random_int32x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s32_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vabaq_s32(
            create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create_int32x4_t_from([1, 2, 3, 4]),
        ));
        check_array_equality(&result, &[-2, -3, -4, -5]).map_err(|e| crate::cpu::with_call(e, "vabaq_s32(create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create_int32x4_t_from([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s32(
                create_random_int32x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s32_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vabaq_s32(
            create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create_int32x4_t_from([1, 2, 3, 4]),
        ));
        check_array_equality(&result, &[0, 1, 2, 3]).map_err(|e| crate::cpu::with_call(e, "vabaq_s32(create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create_int32x4_t_from([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s32(
                create_random_int32x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s8() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vabaq_s8(
            create_int8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create_int8x16_t_from([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
            create_int8x16_t_from([33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48]),
        ));
        check_array_equality(&result, &[17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]).map_err(|e| crate::cpu::with_call(e, "vabaq_s8(create_int8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create_int8x16_t_from([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]), create_int8x16_t_from([33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s8(
                create_random_int8x16_t(),
                create_random_int8x16_t(),
                create_random_int8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s8_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vabaq_s8(
            create_int8x16_t_from([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
            create_int8x16_t_from([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]),
            create_int8x16_t_from([20, 19, 22, 17, 24, 15, 26, 13, 20, 19, 22, 17, 24, 15, 26, 13]),
        ));
        check_array_equality(&result, &[10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]).map_err(|e| crate::cpu::with_call(e, "vabaq_s8(create_int8x16_t_from([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]), create_int8x16_t_from([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]), create_int8x16_t_from([20, 19, 22, 17, 24, 15, 26, 13, 20, 19, 22, 17, 24, 15, 26, 13]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s8(
                create_random_int8x16_t(),
                create_random_int8x16_t(),
                create_random_int8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s8_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vabaq_s8(
            create_int8x16_t_from([
                100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64,
            ]),
            create_int8x16_t_from([
                110, -46, 54, -102, -2, 98, -58, 42, -114, -14, 86, -70, 30, -126, -26, 74,
            ]),
            create_int8x16_t_from([120, -36, 64, -92, 8, 108, -48, 52, -104, -4, 96, -60, 40, -116, -16, 84]),
        ));
        check_array_equality(&result, &[110, -46, 54, -102, -2, 98, -58, 42, -114, -14, 86, -70, 30, -126, -26, 74]).map_err(|e| crate::cpu::with_call(e, "vabaq_s8(create_int8x16_t_from([100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64]), create_int8x16_t_from([110, -46, 54, -102, -2, 98, -58, 42, -114, -14, 86, -70, 30, -126, -26, 74]), create_int8x16_t_from([120, -36, 64, -92, 8, 108, -48, 52, -104, -4, 96, -60, 40, -116, -16, 84]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s8(
                create_random_int8x16_t(),
                create_random_int8x16_t(),
                create_random_int8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s8_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vabaq_s8(
            create_int8x16_t_from([
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
            ]),
            create_int8x16_t_from([
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
            ]),
            create_int8x16_t_from([
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
            ]),
        ));
        check_array_equality(&result, &[-128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128]).map_err(|e| crate::cpu::with_call(e, "vabaq_s8(create_int8x16_t_from([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]), create_int8x16_t_from([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]), create_int8x16_t_from([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s8(
                create_random_int8x16_t(),
                create_random_int8x16_t(),
                create_random_int8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s8_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vabaq_s8(
            create_int8x16_t_from([
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
            ]),
            create_int8x16_t_from([
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
            ]),
            create_int8x16_t_from([
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
            ]),
        ));
        check_array_equality(&result, &[127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127]).map_err(|e| crate::cpu::with_call(e, "vabaq_s8(create_int8x16_t_from([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]), create_int8x16_t_from([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]), create_int8x16_t_from([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s8(
                create_random_int8x16_t(),
                create_random_int8x16_t(),
                create_random_int8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s8_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vabaq_s8(
            create_int8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create_int8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create_int8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vabaq_s8(create_int8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create_int8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create_int8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s8(
                create_random_int8x16_t(),
                create_random_int8x16_t(),
                create_random_int8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s8_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vabaq_s8(
            create_int8x16_t_from([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
            create_int8x16_t_from([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
            create_int8x16_t_from([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vabaq_s8(create_int8x16_t_from([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]), create_int8x16_t_from([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]), create_int8x16_t_from([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s8(
                create_random_int8x16_t(),
                create_random_int8x16_t(),
                create_random_int8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s8_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vabaq_s8(
            create_int8x16_t_from([
                i8::MIN,
                i8::MAX,
                0,
                -1,
                i8::MIN,
                i8::MAX,
                0,
                -1,
                i8::MIN,
                i8::MAX,
                0,
                -1,
                i8::MIN,
                i8::MAX,
                0,
                -1,
            ]),
            create_int8x16_t_from([
                i8::MIN,
                i8::MAX,
                0,
                -1,
                i8::MIN,
                i8::MAX,
                0,
                -1,
                i8::MIN,
                i8::MAX,
                0,
                -1,
                i8::MIN,
                i8::MAX,
                0,
                -1,
            ]),
            create_int8x16_t_from([
                i8::MIN,
                i8::MAX,
                0,
                -1,
                i8::MIN,
                i8::MAX,
                0,
                -1,
                i8::MIN,
                i8::MAX,
                0,
                -1,
                i8::MIN,
                i8::MAX,
                0,
                -1,
            ]),
        ));
        check_array_equality(&result, &[-128, 127, 0, -1, -128, 127, 0, -1, -128, 127, 0, -1, -128, 127, 0, -1]).map_err(|e| crate::cpu::with_call(e, "vabaq_s8(create_int8x16_t_from([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]), create_int8x16_t_from([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]), create_int8x16_t_from([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s8(
                create_random_int8x16_t(),
                create_random_int8x16_t(),
                create_random_int8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s8_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vabaq_s8(
            create_int8x16_t_from([
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
            ]),
            create_int8x16_t_from([
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
            ]),
            create_int8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[-2, -3, -4, -5, -6, -7, -8, -9, -10, -11, -12, -13, -14, -15, -16, -17]).map_err(|e| crate::cpu::with_call(e, "vabaq_s8(create_int8x16_t_from([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]), create_int8x16_t_from([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]), create_int8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s8(
                create_random_int8x16_t(),
                create_random_int8x16_t(),
                create_random_int8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_s8_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vabaq_s8(
            create_int8x16_t_from([
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
                i8::MAX,
            ]),
            create_int8x16_t_from([
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
                i8::MIN,
            ]),
            create_int8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]).map_err(|e| crate::cpu::with_call(e, "vabaq_s8(create_int8x16_t_from([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]), create_int8x16_t_from([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]), create_int8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_s8(
                create_random_int8x16_t(),
                create_random_int8x16_t(),
                create_random_int8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u16() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vabaq_u16(
            create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
            create_uint16x8_t_from([17, 18, 19, 20, 21, 22, 23, 24]),
        ));
        check_array_equality(&result, &[9, 10, 11, 12, 13, 14, 15, 16]).map_err(|e| crate::cpu::with_call(e, "vabaq_u16(create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]), create_uint16x8_t_from([17, 18, 19, 20, 21, 22, 23, 24]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u16(
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u16_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vabaq_u16(
            create_uint16x8_t_from([0, 65535, 2, 65533, 4, 65531, 6, 65529]),
            create_uint16x8_t_from([10, 9, 12, 7, 14, 5, 16, 3]),
            create_uint16x8_t_from([20, 19, 22, 17, 24, 15, 26, 13]),
        ));
        check_array_equality(&result, &[10, 9, 12, 7, 14, 5, 16, 3]).map_err(|e| crate::cpu::with_call(e, "vabaq_u16(create_uint16x8_t_from([0, 65535, 2, 65533, 4, 65531, 6, 65529]), create_uint16x8_t_from([10, 9, 12, 7, 14, 5, 16, 3]), create_uint16x8_t_from([20, 19, 22, 17, 24, 15, 26, 13]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u16(
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u16_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vabaq_u16(
            create_uint16x8_t_from([100, 200, 300, 400, 500, 600, 700, 800]),
            create_uint16x8_t_from([110, 210, 310, 410, 510, 610, 710, 810]),
            create_uint16x8_t_from([120, 220, 320, 420, 520, 620, 720, 820]),
        ));
        check_array_equality(&result, &[110, 210, 310, 410, 510, 610, 710, 810]).map_err(|e| crate::cpu::with_call(e, "vabaq_u16(create_uint16x8_t_from([100, 200, 300, 400, 500, 600, 700, 800]), create_uint16x8_t_from([110, 210, 310, 410, 510, 610, 710, 810]), create_uint16x8_t_from([120, 220, 320, 420, 520, 620, 720, 820]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u16(
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u16_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vabaq_u16(
            create_uint16x8_t_from([
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
            ]),
            create_uint16x8_t_from([
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
            ]),
            create_uint16x8_t_from([
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
            ]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vabaq_u16(create_uint16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]), create_uint16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]), create_uint16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u16(
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u16_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vabaq_u16(
            create_uint16x8_t_from([
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
            ]),
            create_uint16x8_t_from([
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
            ]),
            create_uint16x8_t_from([
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
            ]),
        ));
        check_array_equality(&result, &[65535, 65535, 65535, 65535, 65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vabaq_u16(create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u16(
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u16_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vabaq_u16(
            create_uint16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
            create_uint16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
            create_uint16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vabaq_u16(create_uint16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]), create_uint16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]), create_uint16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u16(
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u16_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vabaq_u16(
            create_uint16x8_t_from([
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
            ]),
            create_uint16x8_t_from([
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
            ]),
            create_uint16x8_t_from([
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
            ]),
        ));
        check_array_equality(&result, &[65535, 65535, 65535, 65535, 65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vabaq_u16(create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u16(
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u16_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vabaq_u16(
            create_uint16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]),
            create_uint16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]),
            create_uint16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]),
        ));
        check_array_equality(&result, &[0, 65535, 0, 65535, 0, 65535, 0, 65535]).map_err(|e| crate::cpu::with_call(e, "vabaq_u16(create_uint16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]), create_uint16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]), create_uint16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u16(
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u16_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vabaq_u16(
            create_uint16x8_t_from([
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
            ]),
            create_uint16x8_t_from([
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
            ]),
            create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[65534, 65533, 65532, 65531, 65530, 65529, 65528, 65527]).map_err(|e| crate::cpu::with_call(e, "vabaq_u16(create_uint16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]), create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u16(
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u16_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vabaq_u16(
            create_uint16x8_t_from([
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
            ]),
            create_uint16x8_t_from([
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
            ]),
            create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[0, 1, 2, 3, 4, 5, 6, 7]).map_err(|e| crate::cpu::with_call(e, "vabaq_u16(create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_uint16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]), create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u16(
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u32() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vabaq_u32(
            create_uint32x4_t_from([1, 2, 3, 4]),
            create_uint32x4_t_from([5, 6, 7, 8]),
            create_uint32x4_t_from([9, 10, 11, 12]),
        ));
        check_array_equality(&result, &[5, 6, 7, 8]).map_err(|e| crate::cpu::with_call(e, "vabaq_u32(create_uint32x4_t_from([1, 2, 3, 4]), create_uint32x4_t_from([5, 6, 7, 8]), create_uint32x4_t_from([9, 10, 11, 12]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u32(
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u32_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vabaq_u32(
            create_uint32x4_t_from([0, 4294967295, 2, 4294967293]),
            create_uint32x4_t_from([10, 9, 12, 7]),
            create_uint32x4_t_from([20, 19, 22, 17]),
        ));
        check_array_equality(&result, &[10, 9, 12, 7]).map_err(|e| crate::cpu::with_call(e, "vabaq_u32(create_uint32x4_t_from([0, 4294967295, 2, 4294967293]), create_uint32x4_t_from([10, 9, 12, 7]), create_uint32x4_t_from([20, 19, 22, 17]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u32(
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u32_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vabaq_u32(
            create_uint32x4_t_from([100, 200, 300, 400]),
            create_uint32x4_t_from([110, 210, 310, 410]),
            create_uint32x4_t_from([120, 220, 320, 420]),
        ));
        check_array_equality(&result, &[110, 210, 310, 410]).map_err(|e| crate::cpu::with_call(e, "vabaq_u32(create_uint32x4_t_from([100, 200, 300, 400]), create_uint32x4_t_from([110, 210, 310, 410]), create_uint32x4_t_from([120, 220, 320, 420]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u32(
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u32_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vabaq_u32(
            create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]),
            create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]),
            create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vabaq_u32(create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]), create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]), create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u32(
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u32_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vabaq_u32(
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
        ));
        check_array_equality(&result, &[4294967295, 4294967295, 4294967295, 4294967295]).map_err(|e| crate::cpu::with_call(e, "vabaq_u32(create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]), create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]), create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u32(
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u32_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vabaq_u32(
            create_uint32x4_t_from([0, 0, 0, 0]),
            create_uint32x4_t_from([0, 0, 0, 0]),
            create_uint32x4_t_from([0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vabaq_u32(create_uint32x4_t_from([0, 0, 0, 0]), create_uint32x4_t_from([0, 0, 0, 0]), create_uint32x4_t_from([0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u32(
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u32_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vabaq_u32(
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
        ));
        check_array_equality(&result, &[4294967295, 4294967295, 4294967295, 4294967295]).map_err(|e| crate::cpu::with_call(e, "vabaq_u32(create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]), create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]), create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u32(
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u32_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vabaq_u32(
            create_uint32x4_t_from([u32::MIN, u32::MAX, 0, u32::MAX]),
            create_uint32x4_t_from([u32::MIN, u32::MAX, 0, u32::MAX]),
            create_uint32x4_t_from([u32::MIN, u32::MAX, 0, u32::MAX]),
        ));
        check_array_equality(&result, &[0, 4294967295, 0, 4294967295]).map_err(|e| crate::cpu::with_call(e, "vabaq_u32(create_uint32x4_t_from([u32::MIN, u32::MAX, 0, u32::MAX]), create_uint32x4_t_from([u32::MIN, u32::MAX, 0, u32::MAX]), create_uint32x4_t_from([u32::MIN, u32::MAX, 0, u32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u32(
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u32_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vabaq_u32(
            create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]),
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
            create_uint32x4_t_from([1, 2, 3, 4]),
        ));
        check_array_equality(&result, &[4294967294, 4294967293, 4294967292, 4294967291]).map_err(|e| crate::cpu::with_call(e, "vabaq_u32(create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]), create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]), create_uint32x4_t_from([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u32(
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u32_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vabaq_u32(
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
            create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]),
            create_uint32x4_t_from([1, 2, 3, 4]),
        ));
        check_array_equality(&result, &[0, 1, 2, 3]).map_err(|e| crate::cpu::with_call(e, "vabaq_u32(create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]), create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]), create_uint32x4_t_from([1, 2, 3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u32(
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u8() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vabaq_u8(
            create_uint8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create_uint8x16_t_from([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
            create_uint8x16_t_from([33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48]),
        ));
        check_array_equality(&result, &[17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]).map_err(|e| crate::cpu::with_call(e, "vabaq_u8(create_uint8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create_uint8x16_t_from([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]), create_uint8x16_t_from([33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u8(
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u8_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vabaq_u8(
            create_uint8x16_t_from([0, 255, 2, 253, 4, 251, 6, 249, 0, 255, 2, 253, 4, 251, 6, 249]),
            create_uint8x16_t_from([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]),
            create_uint8x16_t_from([20, 19, 22, 17, 24, 15, 26, 13, 20, 19, 22, 17, 24, 15, 26, 13]),
        ));
        check_array_equality(&result, &[10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]).map_err(|e| crate::cpu::with_call(e, "vabaq_u8(create_uint8x16_t_from([0, 255, 2, 253, 4, 251, 6, 249, 0, 255, 2, 253, 4, 251, 6, 249]), create_uint8x16_t_from([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]), create_uint8x16_t_from([20, 19, 22, 17, 24, 15, 26, 13, 20, 19, 22, 17, 24, 15, 26, 13]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u8(
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u8_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vabaq_u8(
            create_uint8x16_t_from([100, 200, 44, 144, 244, 88, 188, 32, 132, 232, 76, 176, 20, 120, 220, 64]),
            create_uint8x16_t_from([110, 210, 54, 154, 254, 98, 198, 42, 142, 242, 86, 186, 30, 130, 230, 74]),
            create_uint8x16_t_from([120, 220, 64, 164, 8, 108, 208, 52, 152, 252, 96, 196, 40, 140, 240, 84]),
        ));
        check_array_equality(&result, &[110, 210, 54, 154, 234, 98, 198, 42, 142, 242, 86, 186, 30, 130, 230, 74]).map_err(|e| crate::cpu::with_call(e, "vabaq_u8(create_uint8x16_t_from([100, 200, 44, 144, 244, 88, 188, 32, 132, 232, 76, 176, 20, 120, 220, 64]), create_uint8x16_t_from([110, 210, 54, 154, 254, 98, 198, 42, 142, 242, 86, 186, 30, 130, 230, 74]), create_uint8x16_t_from([120, 220, 64, 164, 8, 108, 208, 52, 152, 252, 96, 196, 40, 140, 240, 84]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u8(
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u8_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vabaq_u8(
            create_uint8x16_t_from([
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
            ]),
            create_uint8x16_t_from([
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
            ]),
            create_uint8x16_t_from([
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
            ]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vabaq_u8(create_uint8x16_t_from([u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN]), create_uint8x16_t_from([u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN]), create_uint8x16_t_from([u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u8(
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u8_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vabaq_u8(
            create_uint8x16_t_from([
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
            ]),
            create_uint8x16_t_from([
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
            ]),
            create_uint8x16_t_from([
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
            ]),
        ));
        check_array_equality(&result, &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vabaq_u8(create_uint8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]), create_uint8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]), create_uint8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u8(
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u8_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vabaq_u8(
            create_uint8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create_uint8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create_uint8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vabaq_u8(create_uint8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create_uint8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create_uint8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u8(
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u8_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vabaq_u8(
            create_uint8x16_t_from([
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
            ]),
            create_uint8x16_t_from([
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
            ]),
            create_uint8x16_t_from([
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
            ]),
        ));
        check_array_equality(&result, &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vabaq_u8(create_uint8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]), create_uint8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]), create_uint8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u8(
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u8_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vabaq_u8(
            create_uint8x16_t_from([
                u8::MIN,
                u8::MAX,
                0,
                u8::MAX,
                u8::MIN,
                u8::MAX,
                0,
                u8::MAX,
                u8::MIN,
                u8::MAX,
                0,
                u8::MAX,
                u8::MIN,
                u8::MAX,
                0,
                u8::MAX,
            ]),
            create_uint8x16_t_from([
                u8::MIN,
                u8::MAX,
                0,
                u8::MAX,
                u8::MIN,
                u8::MAX,
                0,
                u8::MAX,
                u8::MIN,
                u8::MAX,
                0,
                u8::MAX,
                u8::MIN,
                u8::MAX,
                0,
                u8::MAX,
            ]),
            create_uint8x16_t_from([
                u8::MIN,
                u8::MAX,
                0,
                u8::MAX,
                u8::MIN,
                u8::MAX,
                0,
                u8::MAX,
                u8::MIN,
                u8::MAX,
                0,
                u8::MAX,
                u8::MIN,
                u8::MAX,
                0,
                u8::MAX,
            ]),
        ));
        check_array_equality(&result, &[0, 255, 0, 255, 0, 255, 0, 255, 0, 255, 0, 255, 0, 255, 0, 255]).map_err(|e| crate::cpu::with_call(e, "vabaq_u8(create_uint8x16_t_from([u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX]), create_uint8x16_t_from([u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX]), create_uint8x16_t_from([u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u8(
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u8_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vabaq_u8(
            create_uint8x16_t_from([
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
            ]),
            create_uint8x16_t_from([
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
            ]),
            create_uint8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[254, 253, 252, 251, 250, 249, 248, 247, 246, 245, 244, 243, 242, 241, 240, 239]).map_err(|e| crate::cpu::with_call(e, "vabaq_u8(create_uint8x16_t_from([u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN]), create_uint8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]), create_uint8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u8(
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vabaq_u8_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vabaq_u8(
            create_uint8x16_t_from([
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
                u8::MAX,
            ]),
            create_uint8x16_t_from([
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
                u8::MIN,
            ]),
            create_uint8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]).map_err(|e| crate::cpu::with_call(e, "vabaq_u8(create_uint8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]), create_uint8x16_t_from([u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN]), create_uint8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vabaq_u8(
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
                create_random_uint8x16_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}
