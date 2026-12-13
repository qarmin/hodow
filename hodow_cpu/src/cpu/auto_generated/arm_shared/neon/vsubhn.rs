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

pub(super) fn test_arm_shared_neon_vsubhn_high_s16() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vsubhn_high_s16(
            create_int8x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
            create_int16x8_t_from([17, 18, 19, 20, 21, 22, 23, 24]),
        ));
        check_array_equality(&result, &[1, 2, 3, 4, 5, 6, 7, 8, -1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s16(create_int8x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]), create_int16x8_t_from([17, 18, 19, 20, 21, 22, 23, 24]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s16(
                create_random_int8x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s16_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vsubhn_high_s16(
            create_int8x8_t_from([0, -1, 2, -3, 4, -5, 6, -7]),
            create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[0, -1, 2, -3, 4, -5, 6, -7, -1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s16(create_int8x8_t_from([0, -1, 2, -3, 4, -5, 6, -7]), create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s16(
                create_random_int8x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s16_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vsubhn_high_s16(
            create_int8x8_t_from([100, -56, 44, -112, -12, 88, -68, 32]),
            create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[100, -56, 44, -112, -12, 88, -68, 32, -1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s16(create_int8x8_t_from([100, -56, 44, -112, -12, 88, -68, 32]), create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s16(
                create_random_int8x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s16_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vsubhn_high_s16(
            create_int8x8_t_from([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]),
            create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[-128, -128, -128, -128, -128, -128, -128, -128, -1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s16(create_int8x8_t_from([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]), create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s16(
                create_random_int8x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s16_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vsubhn_high_s16(
            create_int8x8_t_from([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]),
            create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[127, 127, 127, 127, 127, 127, 127, 127, -1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s16(create_int8x8_t_from([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]), create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s16(
                create_random_int8x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s16_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vsubhn_high_s16(
            create_int8x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
            create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, -1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s16(create_int8x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]), create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s16(
                create_random_int8x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s16_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vsubhn_high_s16(
            create_int8x8_t_from([-1, -1, -1, -1, -1, -1, -1, -1]),
            create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s16(create_int8x8_t_from([-1, -1, -1, -1, -1, -1, -1, -1]), create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s16(
                create_random_int8x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s16_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vsubhn_high_s16(
            create_int8x8_t_from([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]),
            create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[-128, 127, 0, -1, -128, 127, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s16(create_int8x8_t_from([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]), create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s16(
                create_random_int8x8_t(),
                create_random_int16x8_t(),
                create_random_int16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s32() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vsubhn_high_s32(
            create_int16x4_t_from([1, 2, 3, 4]),
            create_int32x4_t_from([5, 6, 7, 8]),
            create_int32x4_t_from([9, 10, 11, 12]),
        ));
        check_array_equality(&result, &[1, 2, 3, 4, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s32(create_int16x4_t_from([1, 2, 3, 4]), create_int32x4_t_from([5, 6, 7, 8]), create_int32x4_t_from([9, 10, 11, 12]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s32(
                create_random_int16x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s32_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vsubhn_high_s32(
            create_int16x4_t_from([0, -1, 2, -3]),
            create_int32x4_t_from([1, 2, 3, 4]),
            create_int32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[0, -1, 2, -3, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s32(create_int16x4_t_from([0, -1, 2, -3]), create_int32x4_t_from([1, 2, 3, 4]), create_int32x4_t_from([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s32(
                create_random_int16x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s32_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vsubhn_high_s32(
            create_int16x4_t_from([100, 200, 300, 400]),
            create_int32x4_t_from([1, 2, 3, 4]),
            create_int32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[100, 200, 300, 400, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s32(create_int16x4_t_from([100, 200, 300, 400]), create_int32x4_t_from([1, 2, 3, 4]), create_int32x4_t_from([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s32(
                create_random_int16x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s32_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vsubhn_high_s32(
            create_int16x4_t_from([i16::MIN, i16::MIN, i16::MIN, i16::MIN]),
            create_int32x4_t_from([1, 2, 3, 4]),
            create_int32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[-32768, -32768, -32768, -32768, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s32(create_int16x4_t_from([i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create_int32x4_t_from([1, 2, 3, 4]), create_int32x4_t_from([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s32(
                create_random_int16x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s32_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vsubhn_high_s32(
            create_int16x4_t_from([i16::MAX, i16::MAX, i16::MAX, i16::MAX]),
            create_int32x4_t_from([1, 2, 3, 4]),
            create_int32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[32767, 32767, 32767, 32767, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s32(create_int16x4_t_from([i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create_int32x4_t_from([1, 2, 3, 4]), create_int32x4_t_from([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s32(
                create_random_int16x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s32_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vsubhn_high_s32(
            create_int16x4_t_from([0, 0, 0, 0]),
            create_int32x4_t_from([1, 2, 3, 4]),
            create_int32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s32(create_int16x4_t_from([0, 0, 0, 0]), create_int32x4_t_from([1, 2, 3, 4]), create_int32x4_t_from([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s32(
                create_random_int16x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s32_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vsubhn_high_s32(
            create_int16x4_t_from([-1, -1, -1, -1]),
            create_int32x4_t_from([1, 2, 3, 4]),
            create_int32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s32(create_int16x4_t_from([-1, -1, -1, -1]), create_int32x4_t_from([1, 2, 3, 4]), create_int32x4_t_from([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s32(
                create_random_int16x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s32_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vsubhn_high_s32(
            create_int16x4_t_from([i16::MIN, i16::MAX, 0, -1]),
            create_int32x4_t_from([1, 2, 3, 4]),
            create_int32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[-32768, 32767, 0, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s32(create_int16x4_t_from([i16::MIN, i16::MAX, 0, -1]), create_int32x4_t_from([1, 2, 3, 4]), create_int32x4_t_from([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s32(
                create_random_int16x4_t(),
                create_random_int32x4_t(),
                create_random_int32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s64() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vsubhn_high_s64(
            create_int32x2_t_from([1, 2]),
            create_int64x2_t_from([3, 4]),
            create_int64x2_t_from([5, 6]),
        ));
        check_array_equality(&result, &[1, 2, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s64(create_int32x2_t_from([1, 2]), create_int64x2_t_from([3, 4]), create_int64x2_t_from([5, 6]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s64(
                create_random_int32x2_t(),
                create_random_int64x2_t(),
                create_random_int64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s64_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vsubhn_high_s64(
            create_int32x2_t_from([0, -1]),
            create_int64x2_t_from([1, 2]),
            create_int64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[0, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s64(create_int32x2_t_from([0, -1]), create_int64x2_t_from([1, 2]), create_int64x2_t_from([3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s64(
                create_random_int32x2_t(),
                create_random_int64x2_t(),
                create_random_int64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s64_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vsubhn_high_s64(
            create_int32x2_t_from([100, 200]),
            create_int64x2_t_from([1, 2]),
            create_int64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[100, 200, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s64(create_int32x2_t_from([100, 200]), create_int64x2_t_from([1, 2]), create_int64x2_t_from([3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s64(
                create_random_int32x2_t(),
                create_random_int64x2_t(),
                create_random_int64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s64_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vsubhn_high_s64(
            create_int32x2_t_from([i32::MIN, i32::MIN]),
            create_int64x2_t_from([1, 2]),
            create_int64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[-2147483648, -2147483648, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s64(create_int32x2_t_from([i32::MIN, i32::MIN]), create_int64x2_t_from([1, 2]), create_int64x2_t_from([3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s64(
                create_random_int32x2_t(),
                create_random_int64x2_t(),
                create_random_int64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s64_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vsubhn_high_s64(
            create_int32x2_t_from([i32::MAX, i32::MAX]),
            create_int64x2_t_from([1, 2]),
            create_int64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[2147483647, 2147483647, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s64(create_int32x2_t_from([i32::MAX, i32::MAX]), create_int64x2_t_from([1, 2]), create_int64x2_t_from([3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s64(
                create_random_int32x2_t(),
                create_random_int64x2_t(),
                create_random_int64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s64_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vsubhn_high_s64(
            create_int32x2_t_from([0, 0]),
            create_int64x2_t_from([1, 2]),
            create_int64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[0, 0, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s64(create_int32x2_t_from([0, 0]), create_int64x2_t_from([1, 2]), create_int64x2_t_from([3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s64(
                create_random_int32x2_t(),
                create_random_int64x2_t(),
                create_random_int64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s64_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vsubhn_high_s64(
            create_int32x2_t_from([-1, -1]),
            create_int64x2_t_from([1, 2]),
            create_int64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s64(create_int32x2_t_from([-1, -1]), create_int64x2_t_from([1, 2]), create_int64x2_t_from([3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s64(
                create_random_int32x2_t(),
                create_random_int64x2_t(),
                create_random_int64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_s64_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vsubhn_high_s64(
            create_int32x2_t_from([i32::MIN, i32::MAX]),
            create_int64x2_t_from([1, 2]),
            create_int64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[-2147483648, 2147483647, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_s64(create_int32x2_t_from([i32::MIN, i32::MAX]), create_int64x2_t_from([1, 2]), create_int64x2_t_from([3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_s64(
                create_random_int32x2_t(),
                create_random_int64x2_t(),
                create_random_int64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u16() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vsubhn_high_u16(
            create_uint8x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
            create_uint16x8_t_from([17, 18, 19, 20, 21, 22, 23, 24]),
        ));
        check_array_equality(&result, &[1, 2, 3, 4, 5, 6, 7, 8, 255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u16(create_uint8x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]), create_uint16x8_t_from([17, 18, 19, 20, 21, 22, 23, 24]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u16(
                create_random_uint8x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u16_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vsubhn_high_u16(
            create_uint8x8_t_from([0, 255, 2, 253, 4, 251, 6, 249]),
            create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[0, 255, 2, 253, 4, 251, 6, 249, 255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u16(create_uint8x8_t_from([0, 255, 2, 253, 4, 251, 6, 249]), create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u16(
                create_random_uint8x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u16_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vsubhn_high_u16(
            create_uint8x8_t_from([100, 200, 44, 144, 244, 88, 188, 32]),
            create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[100, 200, 44, 144, 244, 88, 188, 32, 255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u16(create_uint8x8_t_from([100, 200, 44, 144, 244, 88, 188, 32]), create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u16(
                create_random_uint8x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u16_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vsubhn_high_u16(
            create_uint8x8_t_from([u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN]),
            create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u16(create_uint8x8_t_from([u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN]), create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u16(
                create_random_uint8x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u16_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vsubhn_high_u16(
            create_uint8x8_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]),
            create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u16(create_uint8x8_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]), create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u16(
                create_random_uint8x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u16_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vsubhn_high_u16(
            create_uint8x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
            create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u16(create_uint8x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]), create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u16(
                create_random_uint8x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u16_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vsubhn_high_u16(
            create_uint8x8_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]),
            create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u16(create_uint8x8_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]), create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u16(
                create_random_uint8x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u16_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vsubhn_high_u16(
            create_uint8x8_t_from([u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX]),
            create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[0, 255, 0, 255, 0, 255, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u16(create_uint8x8_t_from([u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX]), create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u16(
                create_random_uint8x8_t(),
                create_random_uint16x8_t(),
                create_random_uint16x8_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u32() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vsubhn_high_u32(
            create_uint16x4_t_from([1, 2, 3, 4]),
            create_uint32x4_t_from([5, 6, 7, 8]),
            create_uint32x4_t_from([9, 10, 11, 12]),
        ));
        check_array_equality(&result, &[1, 2, 3, 4, 65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u32(create_uint16x4_t_from([1, 2, 3, 4]), create_uint32x4_t_from([5, 6, 7, 8]), create_uint32x4_t_from([9, 10, 11, 12]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u32(
                create_random_uint16x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u32_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vsubhn_high_u32(
            create_uint16x4_t_from([0, 65535, 2, 65533]),
            create_uint32x4_t_from([1, 2, 3, 4]),
            create_uint32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[0, 65535, 2, 65533, 65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u32(create_uint16x4_t_from([0, 65535, 2, 65533]), create_uint32x4_t_from([1, 2, 3, 4]), create_uint32x4_t_from([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u32(
                create_random_uint16x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u32_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vsubhn_high_u32(
            create_uint16x4_t_from([100, 200, 300, 400]),
            create_uint32x4_t_from([1, 2, 3, 4]),
            create_uint32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[100, 200, 300, 400, 65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u32(create_uint16x4_t_from([100, 200, 300, 400]), create_uint32x4_t_from([1, 2, 3, 4]), create_uint32x4_t_from([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u32(
                create_random_uint16x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u32_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vsubhn_high_u32(
            create_uint16x4_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN]),
            create_uint32x4_t_from([1, 2, 3, 4]),
            create_uint32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u32(create_uint16x4_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN]), create_uint32x4_t_from([1, 2, 3, 4]), create_uint32x4_t_from([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u32(
                create_random_uint16x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u32_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vsubhn_high_u32(
            create_uint16x4_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX]),
            create_uint32x4_t_from([1, 2, 3, 4]),
            create_uint32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[65535, 65535, 65535, 65535, 65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u32(create_uint16x4_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_uint32x4_t_from([1, 2, 3, 4]), create_uint32x4_t_from([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u32(
                create_random_uint16x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u32_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vsubhn_high_u32(
            create_uint16x4_t_from([0, 0, 0, 0]),
            create_uint32x4_t_from([1, 2, 3, 4]),
            create_uint32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u32(create_uint16x4_t_from([0, 0, 0, 0]), create_uint32x4_t_from([1, 2, 3, 4]), create_uint32x4_t_from([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u32(
                create_random_uint16x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u32_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vsubhn_high_u32(
            create_uint16x4_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX]),
            create_uint32x4_t_from([1, 2, 3, 4]),
            create_uint32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[65535, 65535, 65535, 65535, 65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u32(create_uint16x4_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_uint32x4_t_from([1, 2, 3, 4]), create_uint32x4_t_from([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u32(
                create_random_uint16x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u32_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vsubhn_high_u32(
            create_uint16x4_t_from([u16::MIN, u16::MAX, 0, u16::MAX]),
            create_uint32x4_t_from([1, 2, 3, 4]),
            create_uint32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[0, 65535, 0, 65535, 65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u32(create_uint16x4_t_from([u16::MIN, u16::MAX, 0, u16::MAX]), create_uint32x4_t_from([1, 2, 3, 4]), create_uint32x4_t_from([5, 6, 7, 8]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u32(
                create_random_uint16x4_t(),
                create_random_uint32x4_t(),
                create_random_uint32x4_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u64() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vsubhn_high_u64(
            create_uint32x2_t_from([1, 2]),
            create_uint64x2_t_from([3, 4]),
            create_uint64x2_t_from([5, 6]),
        ));
        check_array_equality(&result, &[1, 2, 4294967295, 4294967295]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u64(create_uint32x2_t_from([1, 2]), create_uint64x2_t_from([3, 4]), create_uint64x2_t_from([5, 6]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u64(
                create_random_uint32x2_t(),
                create_random_uint64x2_t(),
                create_random_uint64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u64_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vsubhn_high_u64(
            create_uint32x2_t_from([0, 4294967295]),
            create_uint64x2_t_from([1, 2]),
            create_uint64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[0, 4294967295, 4294967295, 4294967295]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u64(create_uint32x2_t_from([0, 4294967295]), create_uint64x2_t_from([1, 2]), create_uint64x2_t_from([3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u64(
                create_random_uint32x2_t(),
                create_random_uint64x2_t(),
                create_random_uint64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u64_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vsubhn_high_u64(
            create_uint32x2_t_from([100, 200]),
            create_uint64x2_t_from([1, 2]),
            create_uint64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[100, 200, 4294967295, 4294967295]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u64(create_uint32x2_t_from([100, 200]), create_uint64x2_t_from([1, 2]), create_uint64x2_t_from([3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u64(
                create_random_uint32x2_t(),
                create_random_uint64x2_t(),
                create_random_uint64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u64_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vsubhn_high_u64(
            create_uint32x2_t_from([u32::MIN, u32::MIN]),
            create_uint64x2_t_from([1, 2]),
            create_uint64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[0, 0, 4294967295, 4294967295]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u64(create_uint32x2_t_from([u32::MIN, u32::MIN]), create_uint64x2_t_from([1, 2]), create_uint64x2_t_from([3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u64(
                create_random_uint32x2_t(),
                create_random_uint64x2_t(),
                create_random_uint64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u64_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vsubhn_high_u64(
            create_uint32x2_t_from([u32::MAX, u32::MAX]),
            create_uint64x2_t_from([1, 2]),
            create_uint64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[4294967295, 4294967295, 4294967295, 4294967295]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u64(create_uint32x2_t_from([u32::MAX, u32::MAX]), create_uint64x2_t_from([1, 2]), create_uint64x2_t_from([3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u64(
                create_random_uint32x2_t(),
                create_random_uint64x2_t(),
                create_random_uint64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u64_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vsubhn_high_u64(
            create_uint32x2_t_from([0, 0]),
            create_uint64x2_t_from([1, 2]),
            create_uint64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[0, 0, 4294967295, 4294967295]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u64(create_uint32x2_t_from([0, 0]), create_uint64x2_t_from([1, 2]), create_uint64x2_t_from([3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u64(
                create_random_uint32x2_t(),
                create_random_uint64x2_t(),
                create_random_uint64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u64_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vsubhn_high_u64(
            create_uint32x2_t_from([u32::MAX, u32::MAX]),
            create_uint64x2_t_from([1, 2]),
            create_uint64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[4294967295, 4294967295, 4294967295, 4294967295]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u64(create_uint32x2_t_from([u32::MAX, u32::MAX]), create_uint64x2_t_from([1, 2]), create_uint64x2_t_from([3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u64(
                create_random_uint32x2_t(),
                create_random_uint64x2_t(),
                create_random_uint64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_high_u64_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vsubhn_high_u64(
            create_uint32x2_t_from([u32::MIN, u32::MAX]),
            create_uint64x2_t_from([1, 2]),
            create_uint64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[0, 4294967295, 4294967295, 4294967295]).map_err(|e| crate::cpu::with_call(e, "vsubhn_high_u64(create_uint32x2_t_from([u32::MIN, u32::MAX]), create_uint64x2_t_from([1, 2]), create_uint64x2_t_from([3, 4]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_high_u64(
                create_random_uint32x2_t(),
                create_random_uint64x2_t(),
                create_random_uint64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s16() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x8_t_to_i8_array(vsubhn_s16(
            create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_s16(create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s16_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x8_t_to_i8_array(vsubhn_s16(
            create_int16x8_t_from([0, -1, 2, -3, 4, -5, 6, -7]),
            create_int16x8_t_from([10, 9, 12, 7, 14, 5, 16, 3]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_s16(create_int16x8_t_from([0, -1, 2, -3, 4, -5, 6, -7]), create_int16x8_t_from([10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s16_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x8_t_to_i8_array(vsubhn_s16(
            create_int16x8_t_from([100, 200, 300, 400, 500, 600, 700, 800]),
            create_int16x8_t_from([110, 210, 310, 410, 510, 610, 710, 810]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_s16(create_int16x8_t_from([100, 200, 300, 400, 500, 600, 700, 800]), create_int16x8_t_from([110, 210, 310, 410, 510, 610, 710, 810]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s16_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x8_t_to_i8_array(vsubhn_s16(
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
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_s16(create_int16x8_t_from([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create_int16x8_t_from([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s16_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x8_t_to_i8_array(vsubhn_s16(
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
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_s16(create_int16x8_t_from([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create_int16x8_t_from([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s16_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x8_t_to_i8_array(vsubhn_s16(
            create_int16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
            create_int16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_s16(create_int16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]), create_int16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s16_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x8_t_to_i8_array(vsubhn_s16(
            create_int16x8_t_from([-1, -1, -1, -1, -1, -1, -1, -1]),
            create_int16x8_t_from([-1, -1, -1, -1, -1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_s16(create_int16x8_t_from([-1, -1, -1, -1, -1, -1, -1, -1]), create_int16x8_t_from([-1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s16_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x8_t_to_i8_array(vsubhn_s16(
            create_int16x8_t_from([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]),
            create_int16x8_t_from([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_s16(create_int16x8_t_from([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]), create_int16x8_t_from([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s16_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x8_t_to_i8_array(vsubhn_s16(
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
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_s16(create_int16x8_t_from([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create_int16x8_t_from([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s16_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x8_t_to_i8_array(vsubhn_s16(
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
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_s16(create_int16x8_t_from([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create_int16x8_t_from([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s32() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x4_t_to_i16_array(vsubhn_s32(
            create_int32x4_t_from([1, 2, 3, 4]),
            create_int32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_s32(create_int32x4_t_from([1, 2, 3, 4]), create_int32x4_t_from([5, 6, 7, 8]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s32_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x4_t_to_i16_array(vsubhn_s32(
            create_int32x4_t_from([0, -1, 2, -3]),
            create_int32x4_t_from([10, 9, 12, 7]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_s32(create_int32x4_t_from([0, -1, 2, -3]), create_int32x4_t_from([10, 9, 12, 7]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s32_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x4_t_to_i16_array(vsubhn_s32(
            create_int32x4_t_from([100, 200, 300, 400]),
            create_int32x4_t_from([110, 210, 310, 410]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_s32(create_int32x4_t_from([100, 200, 300, 400]), create_int32x4_t_from([110, 210, 310, 410]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s32_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x4_t_to_i16_array(vsubhn_s32(
            create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_s32(create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s32_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x4_t_to_i16_array(vsubhn_s32(
            create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_s32(create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s32_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x4_t_to_i16_array(vsubhn_s32(
            create_int32x4_t_from([0, 0, 0, 0]),
            create_int32x4_t_from([0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_s32(create_int32x4_t_from([0, 0, 0, 0]), create_int32x4_t_from([0, 0, 0, 0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s32_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x4_t_to_i16_array(vsubhn_s32(
            create_int32x4_t_from([-1, -1, -1, -1]),
            create_int32x4_t_from([-1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_s32(create_int32x4_t_from([-1, -1, -1, -1]), create_int32x4_t_from([-1, -1, -1, -1]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s32_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x4_t_to_i16_array(vsubhn_s32(
            create_int32x4_t_from([i32::MIN, i32::MAX, 0, -1]),
            create_int32x4_t_from([i32::MIN, i32::MAX, 0, -1]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_s32(create_int32x4_t_from([i32::MIN, i32::MAX, 0, -1]), create_int32x4_t_from([i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s32_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x4_t_to_i16_array(vsubhn_s32(
            create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_s32(create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s32_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x4_t_to_i16_array(vsubhn_s32(
            create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vsubhn_s32(create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s64() -> Result<Verdict, String> {
    unsafe {
        let result =
            unpack_int32x2_t_to_i32_array(vsubhn_s64(create_int64x2_t_from([1, 2]), create_int64x2_t_from([3, 4])));
        check_array_equality(&result, &[-1, -1]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_s64(create_int64x2_t_from([1, 2]), create_int64x2_t_from([3, 4]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s64_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x2_t_to_i32_array(vsubhn_s64(
            create_int64x2_t_from([0, -1]),
            create_int64x2_t_from([10, 9]),
        ));
        check_array_equality(&result, &[-1, -1]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_s64(create_int64x2_t_from([0, -1]), create_int64x2_t_from([10, 9]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s64_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x2_t_to_i32_array(vsubhn_s64(
            create_int64x2_t_from([100, 200]),
            create_int64x2_t_from([110, 210]),
        ));
        check_array_equality(&result, &[-1, -1]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_s64(create_int64x2_t_from([100, 200]), create_int64x2_t_from([110, 210]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s64_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x2_t_to_i32_array(vsubhn_s64(
            create_int64x2_t_from([i64::MIN, i64::MIN]),
            create_int64x2_t_from([i64::MIN, i64::MIN]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_s64(create_int64x2_t_from([i64::MIN, i64::MIN]), create_int64x2_t_from([i64::MIN, i64::MIN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s64_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x2_t_to_i32_array(vsubhn_s64(
            create_int64x2_t_from([i64::MAX, i64::MAX]),
            create_int64x2_t_from([i64::MAX, i64::MAX]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_s64(create_int64x2_t_from([i64::MAX, i64::MAX]), create_int64x2_t_from([i64::MAX, i64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s64_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result =
            unpack_int32x2_t_to_i32_array(vsubhn_s64(create_int64x2_t_from([0, 0]), create_int64x2_t_from([0, 0])));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_s64(create_int64x2_t_from([0, 0]), create_int64x2_t_from([0, 0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s64_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x2_t_to_i32_array(vsubhn_s64(
            create_int64x2_t_from([-1, -1]),
            create_int64x2_t_from([-1, -1]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_s64(create_int64x2_t_from([-1, -1]), create_int64x2_t_from([-1, -1]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s64_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x2_t_to_i32_array(vsubhn_s64(
            create_int64x2_t_from([i64::MIN, i64::MAX]),
            create_int64x2_t_from([i64::MIN, i64::MAX]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_s64(create_int64x2_t_from([i64::MIN, i64::MAX]), create_int64x2_t_from([i64::MIN, i64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s64_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x2_t_to_i32_array(vsubhn_s64(
            create_int64x2_t_from([i64::MIN, i64::MIN]),
            create_int64x2_t_from([i64::MAX, i64::MAX]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_s64(create_int64x2_t_from([i64::MIN, i64::MIN]), create_int64x2_t_from([i64::MAX, i64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_s64_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x2_t_to_i32_array(vsubhn_s64(
            create_int64x2_t_from([i64::MAX, i64::MAX]),
            create_int64x2_t_from([i64::MIN, i64::MIN]),
        ));
        check_array_equality(&result, &[-1, -1]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_s64(create_int64x2_t_from([i64::MAX, i64::MAX]), create_int64x2_t_from([i64::MIN, i64::MIN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u16() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x8_t_to_u8_array(vsubhn_u16(
            create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u16(create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u16_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x8_t_to_u8_array(vsubhn_u16(
            create_uint16x8_t_from([0, 65535, 2, 65533, 4, 65531, 6, 65529]),
            create_uint16x8_t_from([10, 9, 12, 7, 14, 5, 16, 3]),
        ));
        check_array_equality(&result, &[255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u16(create_uint16x8_t_from([0, 65535, 2, 65533, 4, 65531, 6, 65529]), create_uint16x8_t_from([10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u16_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x8_t_to_u8_array(vsubhn_u16(
            create_uint16x8_t_from([100, 200, 300, 400, 500, 600, 700, 800]),
            create_uint16x8_t_from([110, 210, 310, 410, 510, 610, 710, 810]),
        ));
        check_array_equality(&result, &[255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u16(create_uint16x8_t_from([100, 200, 300, 400, 500, 600, 700, 800]), create_uint16x8_t_from([110, 210, 310, 410, 510, 610, 710, 810]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u16_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x8_t_to_u8_array(vsubhn_u16(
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
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u16(create_uint16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]), create_uint16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u16_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x8_t_to_u8_array(vsubhn_u16(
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
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u16(create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u16_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x8_t_to_u8_array(vsubhn_u16(
            create_uint16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
            create_uint16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u16(create_uint16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]), create_uint16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u16_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x8_t_to_u8_array(vsubhn_u16(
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
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u16(create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u16_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x8_t_to_u8_array(vsubhn_u16(
            create_uint16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]),
            create_uint16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u16(create_uint16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]), create_uint16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u16_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x8_t_to_u8_array(vsubhn_u16(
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
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u16(create_uint16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]), create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u16_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x8_t_to_u8_array(vsubhn_u16(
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
        ));
        check_array_equality(&result, &[255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u16(create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_uint16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u32() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x4_t_to_u16_array(vsubhn_u32(
            create_uint32x4_t_from([1, 2, 3, 4]),
            create_uint32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[65535, 65535, 65535, 65535]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_u32(create_uint32x4_t_from([1, 2, 3, 4]), create_uint32x4_t_from([5, 6, 7, 8]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u32_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x4_t_to_u16_array(vsubhn_u32(
            create_uint32x4_t_from([0, 4294967295, 2, 4294967293]),
            create_uint32x4_t_from([10, 9, 12, 7]),
        ));
        check_array_equality(&result, &[65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u32(create_uint32x4_t_from([0, 4294967295, 2, 4294967293]), create_uint32x4_t_from([10, 9, 12, 7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u32_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x4_t_to_u16_array(vsubhn_u32(
            create_uint32x4_t_from([100, 200, 300, 400]),
            create_uint32x4_t_from([110, 210, 310, 410]),
        ));
        check_array_equality(&result, &[65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u32(create_uint32x4_t_from([100, 200, 300, 400]), create_uint32x4_t_from([110, 210, 310, 410]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u32_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x4_t_to_u16_array(vsubhn_u32(
            create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]),
            create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u32(create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]), create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u32_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x4_t_to_u16_array(vsubhn_u32(
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u32(create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]), create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u32_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x4_t_to_u16_array(vsubhn_u32(
            create_uint32x4_t_from([0, 0, 0, 0]),
            create_uint32x4_t_from([0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_u32(create_uint32x4_t_from([0, 0, 0, 0]), create_uint32x4_t_from([0, 0, 0, 0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u32_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x4_t_to_u16_array(vsubhn_u32(
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u32(create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]), create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u32_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x4_t_to_u16_array(vsubhn_u32(
            create_uint32x4_t_from([u32::MIN, u32::MAX, 0, u32::MAX]),
            create_uint32x4_t_from([u32::MIN, u32::MAX, 0, u32::MAX]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u32(create_uint32x4_t_from([u32::MIN, u32::MAX, 0, u32::MAX]), create_uint32x4_t_from([u32::MIN, u32::MAX, 0, u32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u32_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x4_t_to_u16_array(vsubhn_u32(
            create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]),
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u32(create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]), create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u32_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x4_t_to_u16_array(vsubhn_u32(
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
            create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]),
        ));
        check_array_equality(&result, &[65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u32(create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]), create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u64() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x2_t_to_u32_array(vsubhn_u64(
            create_uint64x2_t_from([1, 2]),
            create_uint64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[4294967295, 4294967295]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_u64(create_uint64x2_t_from([1, 2]), create_uint64x2_t_from([3, 4]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u64_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x2_t_to_u32_array(vsubhn_u64(
            create_uint64x2_t_from([0, 18446744073709551615]),
            create_uint64x2_t_from([10, 9]),
        ));
        check_array_equality(&result, &[4294967295, 4294967295]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_u64(create_uint64x2_t_from([0, 18446744073709551615]), create_uint64x2_t_from([10, 9]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u64_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x2_t_to_u32_array(vsubhn_u64(
            create_uint64x2_t_from([100, 200]),
            create_uint64x2_t_from([110, 210]),
        ));
        check_array_equality(&result, &[4294967295, 4294967295]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_u64(create_uint64x2_t_from([100, 200]), create_uint64x2_t_from([110, 210]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u64_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x2_t_to_u32_array(vsubhn_u64(
            create_uint64x2_t_from([u64::MIN, u64::MIN]),
            create_uint64x2_t_from([u64::MIN, u64::MIN]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u64(create_uint64x2_t_from([u64::MIN, u64::MIN]), create_uint64x2_t_from([u64::MIN, u64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u64_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x2_t_to_u32_array(vsubhn_u64(
            create_uint64x2_t_from([u64::MAX, u64::MAX]),
            create_uint64x2_t_from([u64::MAX, u64::MAX]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u64(create_uint64x2_t_from([u64::MAX, u64::MAX]), create_uint64x2_t_from([u64::MAX, u64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u64_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x2_t_to_u32_array(vsubhn_u64(
            create_uint64x2_t_from([0, 0]),
            create_uint64x2_t_from([0, 0]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vsubhn_u64(create_uint64x2_t_from([0, 0]), create_uint64x2_t_from([0, 0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u64_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x2_t_to_u32_array(vsubhn_u64(
            create_uint64x2_t_from([u64::MAX, u64::MAX]),
            create_uint64x2_t_from([u64::MAX, u64::MAX]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u64(create_uint64x2_t_from([u64::MAX, u64::MAX]), create_uint64x2_t_from([u64::MAX, u64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u64_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x2_t_to_u32_array(vsubhn_u64(
            create_uint64x2_t_from([u64::MIN, u64::MAX]),
            create_uint64x2_t_from([u64::MIN, u64::MAX]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u64(create_uint64x2_t_from([u64::MIN, u64::MAX]), create_uint64x2_t_from([u64::MIN, u64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u64_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x2_t_to_u32_array(vsubhn_u64(
            create_uint64x2_t_from([u64::MIN, u64::MIN]),
            create_uint64x2_t_from([u64::MAX, u64::MAX]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u64(create_uint64x2_t_from([u64::MIN, u64::MIN]), create_uint64x2_t_from([u64::MAX, u64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vsubhn_u64_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x2_t_to_u32_array(vsubhn_u64(
            create_uint64x2_t_from([u64::MAX, u64::MAX]),
            create_uint64x2_t_from([u64::MIN, u64::MIN]),
        ));
        check_array_equality(&result, &[4294967295, 4294967295]).map_err(|e| crate::cpu::with_call(e, "vsubhn_u64(create_uint64x2_t_from([u64::MAX, u64::MAX]), create_uint64x2_t_from([u64::MIN, u64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vsubhn_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}
