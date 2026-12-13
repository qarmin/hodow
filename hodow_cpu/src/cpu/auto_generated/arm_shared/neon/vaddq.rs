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

pub(super) fn test_arm_shared_neon_vaddq_f32() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float32x4_t_to_f32_array(vaddq_f32(
            create_float32x4_t_from([1.0, 2.0, 3.0, 4.0]),
            create_float32x4_t_from([5.0, 6.0, 7.0, 8.0]),
        ));
        check_float_array_equality(&result, &[6.0, 8.0, 10.0, 12.0]).map_err(|e| crate::cpu::with_call(e, "vaddq_f32(create_float32x4_t_from([1.0, 2.0, 3.0, 4.0]), create_float32x4_t_from([5.0, 6.0, 7.0, 8.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_f32(create_random_float32x4_t(), create_random_float32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_f32_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float32x4_t_to_f32_array(vaddq_f32(
            create_float32x4_t_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]),
            create_float32x4_t_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]),
        ));
        check_float_array_equality(&result, &[10.0, 8.0, 14.0, 4.0]).map_err(|e| crate::cpu::with_call(e, "vaddq_f32(create_float32x4_t_from([0.0f32, -1.0f32, 2.0f32, -3.0f32]), create_float32x4_t_from([10.0f32, 9.0f32, 12.0f32, 7.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_f32(create_random_float32x4_t(), create_random_float32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_f32_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float32x4_t_to_f32_array(vaddq_f32(
            create_float32x4_t_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]),
            create_float32x4_t_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]),
        ));
        check_float_array_equality(&result, &[210.0, 410.0, 610.0, 810.0]).map_err(|e| crate::cpu::with_call(e, "vaddq_f32(create_float32x4_t_from([100.0f32, 200.0f32, 300.0f32, 400.0f32]), create_float32x4_t_from([110.0f32, 210.0f32, 310.0f32, 410.0f32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_f32(create_random_float32x4_t(), create_random_float32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_f32_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float32x4_t_to_f32_array(vaddq_f32(
            create_float32x4_t_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create_float32x4_t_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[-f32::INFINITY, -f32::INFINITY, -f32::INFINITY, -f32::INFINITY]).map_err(|e| crate::cpu::with_call(e, "vaddq_f32(create_float32x4_t_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create_float32x4_t_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_f32(create_random_float32x4_t(), create_random_float32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_f32_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float32x4_t_to_f32_array(vaddq_f32(
            create_float32x4_t_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create_float32x4_t_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, f32::INFINITY, f32::INFINITY, f32::INFINITY]).map_err(|e| crate::cpu::with_call(e, "vaddq_f32(create_float32x4_t_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create_float32x4_t_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_f32(create_random_float32x4_t(), create_random_float32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_f32_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float32x4_t_to_f32_array(vaddq_f32(
            create_float32x4_t_from([0.0, 0.0, 0.0, 0.0]),
            create_float32x4_t_from([0.0, 0.0, 0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "vaddq_f32(create_float32x4_t_from([0.0, 0.0, 0.0, 0.0]), create_float32x4_t_from([0.0, 0.0, 0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_f32(create_random_float32x4_t(), create_random_float32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_f32_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float32x4_t_to_f32_array(vaddq_f32(
            create_float32x4_t_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
            create_float32x4_t_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]),
        ));
        check_float_array_equality(&result, &[f32::NAN, f32::NAN, f32::NAN, f32::NAN]).map_err(|e| crate::cpu::with_call(e, "vaddq_f32(create_float32x4_t_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]), create_float32x4_t_from([f32::NAN, f32::NAN, f32::NAN, f32::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_f32(create_random_float32x4_t(), create_random_float32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_f32_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float32x4_t_to_f32_array(vaddq_f32(
            create_float32x4_t_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE]),
            create_float32x4_t_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE]),
        ));
        check_float_array_equality(&result, &[f32::INFINITY, -f32::INFINITY, -0.0, 1.1754944e-38]).map_err(|e| crate::cpu::with_call(e, "vaddq_f32(create_float32x4_t_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE]), create_float32x4_t_from([f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::MIN_POSITIVE]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_f32(create_random_float32x4_t(), create_random_float32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_f32_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float32x4_t_to_f32_array(vaddq_f32(
            create_float32x4_t_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
            create_float32x4_t_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "vaddq_f32(create_float32x4_t_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]), create_float32x4_t_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_f32(create_random_float32x4_t(), create_random_float32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_f32_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float32x4_t_to_f32_array(vaddq_f32(
            create_float32x4_t_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]),
            create_float32x4_t_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0, 0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "vaddq_f32(create_float32x4_t_from([f32::MAX, f32::MAX, f32::MAX, f32::MAX]), create_float32x4_t_from([f32::MIN, f32::MIN, f32::MIN, f32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_f32(create_random_float32x4_t(), create_random_float32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s16() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vaddq_s16(
            create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[10, 12, 14, 16, 18, 20, 22, 24]).map_err(|e| crate::cpu::with_call(e, "vaddq_s16(create_int16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_int16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s16_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vaddq_s16(
            create_int16x8_t_from([0, -1, 2, -3, 4, -5, 6, -7]),
            create_int16x8_t_from([10, 9, 12, 7, 14, 5, 16, 3]),
        ));
        check_array_equality(&result, &[10, 8, 14, 4, 18, 0, 22, -4]).map_err(|e| crate::cpu::with_call(e, "vaddq_s16(create_int16x8_t_from([0, -1, 2, -3, 4, -5, 6, -7]), create_int16x8_t_from([10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s16_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vaddq_s16(
            create_int16x8_t_from([100, 200, 300, 400, 500, 600, 700, 800]),
            create_int16x8_t_from([110, 210, 310, 410, 510, 610, 710, 810]),
        ));
        check_array_equality(&result, &[210, 410, 610, 810, 1010, 1210, 1410, 1610]).map_err(|e| crate::cpu::with_call(e, "vaddq_s16(create_int16x8_t_from([100, 200, 300, 400, 500, 600, 700, 800]), create_int16x8_t_from([110, 210, 310, 410, 510, 610, 710, 810]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s16_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vaddq_s16(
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
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_s16(create_int16x8_t_from([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create_int16x8_t_from([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s16_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vaddq_s16(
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
        check_array_equality(&result, &[-2, -2, -2, -2, -2, -2, -2, -2]).map_err(|e| crate::cpu::with_call(e, "vaddq_s16(create_int16x8_t_from([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create_int16x8_t_from([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s16_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vaddq_s16(
            create_int16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
            create_int16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_s16(create_int16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]), create_int16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s16_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vaddq_s16(
            create_int16x8_t_from([-1, -1, -1, -1, -1, -1, -1, -1]),
            create_int16x8_t_from([-1, -1, -1, -1, -1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[-2, -2, -2, -2, -2, -2, -2, -2]).map_err(|e| crate::cpu::with_call(e, "vaddq_s16(create_int16x8_t_from([-1, -1, -1, -1, -1, -1, -1, -1]), create_int16x8_t_from([-1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s16_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vaddq_s16(
            create_int16x8_t_from([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]),
            create_int16x8_t_from([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]),
        ));
        check_array_equality(&result, &[0, -2, 0, -2, 0, -2, 0, -2]).map_err(|e| crate::cpu::with_call(e, "vaddq_s16(create_int16x8_t_from([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]), create_int16x8_t_from([i16::MIN, i16::MAX, 0, -1, i16::MIN, i16::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s16_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vaddq_s16(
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
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vaddq_s16(create_int16x8_t_from([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]), create_int16x8_t_from([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s16_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int16x8_t_to_i16_array(vaddq_s16(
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
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vaddq_s16(create_int16x8_t_from([i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX, i16::MAX]), create_int16x8_t_from([i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN, i16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s16(create_random_int16x8_t(), create_random_int16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s32() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vaddq_s32(
            create_int32x4_t_from([1, 2, 3, 4]),
            create_int32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[6, 8, 10, 12]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_s32(create_int32x4_t_from([1, 2, 3, 4]), create_int32x4_t_from([5, 6, 7, 8]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s32_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vaddq_s32(
            create_int32x4_t_from([0, -1, 2, -3]),
            create_int32x4_t_from([10, 9, 12, 7]),
        ));
        check_array_equality(&result, &[10, 8, 14, 4]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_s32(create_int32x4_t_from([0, -1, 2, -3]), create_int32x4_t_from([10, 9, 12, 7]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s32_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vaddq_s32(
            create_int32x4_t_from([100, 200, 300, 400]),
            create_int32x4_t_from([110, 210, 310, 410]),
        ));
        check_array_equality(&result, &[210, 410, 610, 810]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_s32(create_int32x4_t_from([100, 200, 300, 400]), create_int32x4_t_from([110, 210, 310, 410]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s32_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vaddq_s32(
            create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_s32(create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s32_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vaddq_s32(
            create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        ));
        check_array_equality(&result, &[-2, -2, -2, -2]).map_err(|e| crate::cpu::with_call(e, "vaddq_s32(create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s32_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vaddq_s32(
            create_int32x4_t_from([0, 0, 0, 0]),
            create_int32x4_t_from([0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_s32(create_int32x4_t_from([0, 0, 0, 0]), create_int32x4_t_from([0, 0, 0, 0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s32_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vaddq_s32(
            create_int32x4_t_from([-1, -1, -1, -1]),
            create_int32x4_t_from([-1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[-2, -2, -2, -2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_s32(create_int32x4_t_from([-1, -1, -1, -1]), create_int32x4_t_from([-1, -1, -1, -1]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s32_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vaddq_s32(
            create_int32x4_t_from([i32::MIN, i32::MAX, 0, -1]),
            create_int32x4_t_from([i32::MIN, i32::MAX, 0, -1]),
        ));
        check_array_equality(&result, &[0, -2, 0, -2]).map_err(|e| crate::cpu::with_call(e, "vaddq_s32(create_int32x4_t_from([i32::MIN, i32::MAX, 0, -1]), create_int32x4_t_from([i32::MIN, i32::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s32_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vaddq_s32(
            create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
            create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vaddq_s32(create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]), create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s32_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int32x4_t_to_i32_array(vaddq_s32(
            create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]),
            create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]),
        ));
        check_array_equality(&result, &[-1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vaddq_s32(create_int32x4_t_from([i32::MAX, i32::MAX, i32::MAX, i32::MAX]), create_int32x4_t_from([i32::MIN, i32::MIN, i32::MIN, i32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s32(create_random_int32x4_t(), create_random_int32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s64() -> Result<Verdict, String> {
    unsafe {
        let result =
            unpack_int64x2_t_to_i64_array(vaddq_s64(create_int64x2_t_from([1, 2]), create_int64x2_t_from([3, 4])));
        check_array_equality(&result, &[4, 6]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_s64(create_int64x2_t_from([1, 2]), create_int64x2_t_from([3, 4]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s64_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int64x2_t_to_i64_array(vaddq_s64(
            create_int64x2_t_from([0, -1]),
            create_int64x2_t_from([10, 9]),
        ));
        check_array_equality(&result, &[10, 8]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_s64(create_int64x2_t_from([0, -1]), create_int64x2_t_from([10, 9]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s64_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int64x2_t_to_i64_array(vaddq_s64(
            create_int64x2_t_from([100, 200]),
            create_int64x2_t_from([110, 210]),
        ));
        check_array_equality(&result, &[210, 410]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_s64(create_int64x2_t_from([100, 200]), create_int64x2_t_from([110, 210]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s64_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int64x2_t_to_i64_array(vaddq_s64(
            create_int64x2_t_from([i64::MIN, i64::MIN]),
            create_int64x2_t_from([i64::MIN, i64::MIN]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_s64(create_int64x2_t_from([i64::MIN, i64::MIN]), create_int64x2_t_from([i64::MIN, i64::MIN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s64_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int64x2_t_to_i64_array(vaddq_s64(
            create_int64x2_t_from([i64::MAX, i64::MAX]),
            create_int64x2_t_from([i64::MAX, i64::MAX]),
        ));
        check_array_equality(&result, &[-2, -2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_s64(create_int64x2_t_from([i64::MAX, i64::MAX]), create_int64x2_t_from([i64::MAX, i64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s64_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result =
            unpack_int64x2_t_to_i64_array(vaddq_s64(create_int64x2_t_from([0, 0]), create_int64x2_t_from([0, 0])));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_s64(create_int64x2_t_from([0, 0]), create_int64x2_t_from([0, 0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s64_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int64x2_t_to_i64_array(vaddq_s64(
            create_int64x2_t_from([-1, -1]),
            create_int64x2_t_from([-1, -1]),
        ));
        check_array_equality(&result, &[-2, -2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_s64(create_int64x2_t_from([-1, -1]), create_int64x2_t_from([-1, -1]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s64_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int64x2_t_to_i64_array(vaddq_s64(
            create_int64x2_t_from([i64::MIN, i64::MAX]),
            create_int64x2_t_from([i64::MIN, i64::MAX]),
        ));
        check_array_equality(&result, &[0, -2]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_s64(create_int64x2_t_from([i64::MIN, i64::MAX]), create_int64x2_t_from([i64::MIN, i64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s64_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int64x2_t_to_i64_array(vaddq_s64(
            create_int64x2_t_from([i64::MIN, i64::MIN]),
            create_int64x2_t_from([i64::MAX, i64::MAX]),
        ));
        check_array_equality(&result, &[-1, -1]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_s64(create_int64x2_t_from([i64::MIN, i64::MIN]), create_int64x2_t_from([i64::MAX, i64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s64_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int64x2_t_to_i64_array(vaddq_s64(
            create_int64x2_t_from([i64::MAX, i64::MAX]),
            create_int64x2_t_from([i64::MIN, i64::MIN]),
        ));
        check_array_equality(&result, &[-1, -1]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_s64(create_int64x2_t_from([i64::MAX, i64::MAX]), create_int64x2_t_from([i64::MIN, i64::MIN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s64(create_random_int64x2_t(), create_random_int64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s8() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vaddq_s8(
            create_int8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create_int8x16_t_from([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        ));
        check_array_equality(&result, &[18, 20, 22, 24, 26, 28, 30, 32, 34, 36, 38, 40, 42, 44, 46, 48]).map_err(|e| crate::cpu::with_call(e, "vaddq_s8(create_int8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create_int8x16_t_from([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s8(create_random_int8x16_t(), create_random_int8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s8_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vaddq_s8(
            create_int8x16_t_from([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]),
            create_int8x16_t_from([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]),
        ));
        check_array_equality(&result, &[10, 8, 14, 4, 18, 0, 22, -4, 10, 8, 14, 4, 18, 0, 22, -4]).map_err(|e| crate::cpu::with_call(e, "vaddq_s8(create_int8x16_t_from([0, -1, 2, -3, 4, -5, 6, -7, 0, -1, 2, -3, 4, -5, 6, -7]), create_int8x16_t_from([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s8(create_random_int8x16_t(), create_random_int8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s8_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vaddq_s8(
            create_int8x16_t_from([
                100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64,
            ]),
            create_int8x16_t_from([
                110, -46, 54, -102, -2, 98, -58, 42, -114, -14, 86, -70, 30, -126, -26, 74,
            ]),
        ));
        check_array_equality(&result, &[-46, -102, 98, 42, -14, -70, -126, 74, 18, -38, -94, 106, 50, -6, -62, -118]).map_err(|e| crate::cpu::with_call(e, "vaddq_s8(create_int8x16_t_from([100, -56, 44, -112, -12, 88, -68, 32, -124, -24, 76, -80, 20, 120, -36, 64]), create_int8x16_t_from([110, -46, 54, -102, -2, 98, -58, 42, -114, -14, 86, -70, 30, -126, -26, 74]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s8(create_random_int8x16_t(), create_random_int8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s8_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vaddq_s8(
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
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_s8(create_int8x16_t_from([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]), create_int8x16_t_from([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s8(create_random_int8x16_t(), create_random_int8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s8_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vaddq_s8(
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
        check_array_equality(&result, &[-2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2]).map_err(|e| crate::cpu::with_call(e, "vaddq_s8(create_int8x16_t_from([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]), create_int8x16_t_from([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s8(create_random_int8x16_t(), create_random_int8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s8_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vaddq_s8(
            create_int8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create_int8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_s8(create_int8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create_int8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s8(create_random_int8x16_t(), create_random_int8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s8_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vaddq_s8(
            create_int8x16_t_from([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
            create_int8x16_t_from([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]),
        ));
        check_array_equality(&result, &[-2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2, -2]).map_err(|e| crate::cpu::with_call(e, "vaddq_s8(create_int8x16_t_from([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]), create_int8x16_t_from([-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s8(create_random_int8x16_t(), create_random_int8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s8_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vaddq_s8(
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
        check_array_equality(&result, &[0, -2, 0, -2, 0, -2, 0, -2, 0, -2, 0, -2, 0, -2, 0, -2]).map_err(|e| crate::cpu::with_call(e, "vaddq_s8(create_int8x16_t_from([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]), create_int8x16_t_from([i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1, i8::MIN, i8::MAX, 0, -1]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s8(create_random_int8x16_t(), create_random_int8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s8_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vaddq_s8(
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
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vaddq_s8(create_int8x16_t_from([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]), create_int8x16_t_from([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s8(create_random_int8x16_t(), create_random_int8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_s8_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_int8x16_t_to_i8_array(vaddq_s8(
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
        ));
        check_array_equality(&result, &[-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1]).map_err(|e| crate::cpu::with_call(e, "vaddq_s8(create_int8x16_t_from([i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX, i8::MAX]), create_int8x16_t_from([i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN, i8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_s8(create_random_int8x16_t(), create_random_int8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u16() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vaddq_u16(
            create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[10, 12, 14, 16, 18, 20, 22, 24]).map_err(|e| crate::cpu::with_call(e, "vaddq_u16(create_uint16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_uint16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u16_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vaddq_u16(
            create_uint16x8_t_from([0, 65535, 2, 65533, 4, 65531, 6, 65529]),
            create_uint16x8_t_from([10, 9, 12, 7, 14, 5, 16, 3]),
        ));
        check_array_equality(&result, &[10, 8, 14, 4, 18, 0, 22, 65532]).map_err(|e| crate::cpu::with_call(e, "vaddq_u16(create_uint16x8_t_from([0, 65535, 2, 65533, 4, 65531, 6, 65529]), create_uint16x8_t_from([10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u16_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vaddq_u16(
            create_uint16x8_t_from([100, 200, 300, 400, 500, 600, 700, 800]),
            create_uint16x8_t_from([110, 210, 310, 410, 510, 610, 710, 810]),
        ));
        check_array_equality(&result, &[210, 410, 610, 810, 1010, 1210, 1410, 1610]).map_err(|e| crate::cpu::with_call(e, "vaddq_u16(create_uint16x8_t_from([100, 200, 300, 400, 500, 600, 700, 800]), create_uint16x8_t_from([110, 210, 310, 410, 510, 610, 710, 810]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u16_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vaddq_u16(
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
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_u16(create_uint16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]), create_uint16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u16_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vaddq_u16(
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
        check_array_equality(&result, &[65534, 65534, 65534, 65534, 65534, 65534, 65534, 65534]).map_err(|e| crate::cpu::with_call(e, "vaddq_u16(create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u16_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vaddq_u16(
            create_uint16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
            create_uint16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_u16(create_uint16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]), create_uint16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u16_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vaddq_u16(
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
        check_array_equality(&result, &[65534, 65534, 65534, 65534, 65534, 65534, 65534, 65534]).map_err(|e| crate::cpu::with_call(e, "vaddq_u16(create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u16_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vaddq_u16(
            create_uint16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]),
            create_uint16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]),
        ));
        check_array_equality(&result, &[0, 65534, 0, 65534, 0, 65534, 0, 65534]).map_err(|e| crate::cpu::with_call(e, "vaddq_u16(create_uint16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]), create_uint16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u16_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vaddq_u16(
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
        check_array_equality(&result, &[65535, 65535, 65535, 65535, 65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vaddq_u16(create_uint16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]), create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u16_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint16x8_t_to_u16_array(vaddq_u16(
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
        check_array_equality(&result, &[65535, 65535, 65535, 65535, 65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vaddq_u16(create_uint16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_uint16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u16(create_random_uint16x8_t(), create_random_uint16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u32() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vaddq_u32(
            create_uint32x4_t_from([1, 2, 3, 4]),
            create_uint32x4_t_from([5, 6, 7, 8]),
        ));
        check_array_equality(&result, &[6, 8, 10, 12]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_u32(create_uint32x4_t_from([1, 2, 3, 4]), create_uint32x4_t_from([5, 6, 7, 8]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u32_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vaddq_u32(
            create_uint32x4_t_from([0, 4294967295, 2, 4294967293]),
            create_uint32x4_t_from([10, 9, 12, 7]),
        ));
        check_array_equality(&result, &[10, 8, 14, 4]).map_err(|e| crate::cpu::with_call(e, "vaddq_u32(create_uint32x4_t_from([0, 4294967295, 2, 4294967293]), create_uint32x4_t_from([10, 9, 12, 7]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u32_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vaddq_u32(
            create_uint32x4_t_from([100, 200, 300, 400]),
            create_uint32x4_t_from([110, 210, 310, 410]),
        ));
        check_array_equality(&result, &[210, 410, 610, 810]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_u32(create_uint32x4_t_from([100, 200, 300, 400]), create_uint32x4_t_from([110, 210, 310, 410]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u32_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vaddq_u32(
            create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]),
            create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_u32(create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]), create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u32_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vaddq_u32(
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
        ));
        check_array_equality(&result, &[4294967294, 4294967294, 4294967294, 4294967294]).map_err(|e| crate::cpu::with_call(e, "vaddq_u32(create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]), create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u32_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vaddq_u32(
            create_uint32x4_t_from([0, 0, 0, 0]),
            create_uint32x4_t_from([0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_u32(create_uint32x4_t_from([0, 0, 0, 0]), create_uint32x4_t_from([0, 0, 0, 0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u32_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vaddq_u32(
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
        ));
        check_array_equality(&result, &[4294967294, 4294967294, 4294967294, 4294967294]).map_err(|e| crate::cpu::with_call(e, "vaddq_u32(create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]), create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u32_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vaddq_u32(
            create_uint32x4_t_from([u32::MIN, u32::MAX, 0, u32::MAX]),
            create_uint32x4_t_from([u32::MIN, u32::MAX, 0, u32::MAX]),
        ));
        check_array_equality(&result, &[0, 4294967294, 0, 4294967294]).map_err(|e| crate::cpu::with_call(e, "vaddq_u32(create_uint32x4_t_from([u32::MIN, u32::MAX, 0, u32::MAX]), create_uint32x4_t_from([u32::MIN, u32::MAX, 0, u32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u32_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vaddq_u32(
            create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]),
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
        ));
        check_array_equality(&result, &[4294967295, 4294967295, 4294967295, 4294967295]).map_err(|e| crate::cpu::with_call(e, "vaddq_u32(create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]), create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u32_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint32x4_t_to_u32_array(vaddq_u32(
            create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]),
            create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]),
        ));
        check_array_equality(&result, &[4294967295, 4294967295, 4294967295, 4294967295]).map_err(|e| crate::cpu::with_call(e, "vaddq_u32(create_uint32x4_t_from([u32::MAX, u32::MAX, u32::MAX, u32::MAX]), create_uint32x4_t_from([u32::MIN, u32::MIN, u32::MIN, u32::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u32(create_random_uint32x4_t(), create_random_uint32x4_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u64() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint64x2_t_to_u64_array(vaddq_u64(
            create_uint64x2_t_from([1, 2]),
            create_uint64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[4, 6]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_u64(create_uint64x2_t_from([1, 2]), create_uint64x2_t_from([3, 4]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u64_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint64x2_t_to_u64_array(vaddq_u64(
            create_uint64x2_t_from([0, 18446744073709551615]),
            create_uint64x2_t_from([10, 9]),
        ));
        check_array_equality(&result, &[10, 8]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_u64(create_uint64x2_t_from([0, 18446744073709551615]), create_uint64x2_t_from([10, 9]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u64_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint64x2_t_to_u64_array(vaddq_u64(
            create_uint64x2_t_from([100, 200]),
            create_uint64x2_t_from([110, 210]),
        ));
        check_array_equality(&result, &[210, 410]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_u64(create_uint64x2_t_from([100, 200]), create_uint64x2_t_from([110, 210]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u64_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint64x2_t_to_u64_array(vaddq_u64(
            create_uint64x2_t_from([u64::MIN, u64::MIN]),
            create_uint64x2_t_from([u64::MIN, u64::MIN]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_u64(create_uint64x2_t_from([u64::MIN, u64::MIN]), create_uint64x2_t_from([u64::MIN, u64::MIN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u64_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint64x2_t_to_u64_array(vaddq_u64(
            create_uint64x2_t_from([u64::MAX, u64::MAX]),
            create_uint64x2_t_from([u64::MAX, u64::MAX]),
        ));
        check_array_equality(&result, &[18446744073709551614, 18446744073709551614]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_u64(create_uint64x2_t_from([u64::MAX, u64::MAX]), create_uint64x2_t_from([u64::MAX, u64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u64_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint64x2_t_to_u64_array(vaddq_u64(
            create_uint64x2_t_from([0, 0]),
            create_uint64x2_t_from([0, 0]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_u64(create_uint64x2_t_from([0, 0]), create_uint64x2_t_from([0, 0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u64_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint64x2_t_to_u64_array(vaddq_u64(
            create_uint64x2_t_from([u64::MAX, u64::MAX]),
            create_uint64x2_t_from([u64::MAX, u64::MAX]),
        ));
        check_array_equality(&result, &[18446744073709551614, 18446744073709551614]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_u64(create_uint64x2_t_from([u64::MAX, u64::MAX]), create_uint64x2_t_from([u64::MAX, u64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u64_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint64x2_t_to_u64_array(vaddq_u64(
            create_uint64x2_t_from([u64::MIN, u64::MAX]),
            create_uint64x2_t_from([u64::MIN, u64::MAX]),
        ));
        check_array_equality(&result, &[0, 18446744073709551614]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_u64(create_uint64x2_t_from([u64::MIN, u64::MAX]), create_uint64x2_t_from([u64::MIN, u64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u64_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint64x2_t_to_u64_array(vaddq_u64(
            create_uint64x2_t_from([u64::MIN, u64::MIN]),
            create_uint64x2_t_from([u64::MAX, u64::MAX]),
        ));
        check_array_equality(&result, &[18446744073709551615, 18446744073709551615]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_u64(create_uint64x2_t_from([u64::MIN, u64::MIN]), create_uint64x2_t_from([u64::MAX, u64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u64_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint64x2_t_to_u64_array(vaddq_u64(
            create_uint64x2_t_from([u64::MAX, u64::MAX]),
            create_uint64x2_t_from([u64::MIN, u64::MIN]),
        ));
        check_array_equality(&result, &[18446744073709551615, 18446744073709551615]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_u64(create_uint64x2_t_from([u64::MAX, u64::MAX]), create_uint64x2_t_from([u64::MIN, u64::MIN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u64(create_random_uint64x2_t(), create_random_uint64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u8() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vaddq_u8(
            create_uint8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create_uint8x16_t_from([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        ));
        check_array_equality(&result, &[18, 20, 22, 24, 26, 28, 30, 32, 34, 36, 38, 40, 42, 44, 46, 48]).map_err(|e| crate::cpu::with_call(e, "vaddq_u8(create_uint8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create_uint8x16_t_from([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u8(create_random_uint8x16_t(), create_random_uint8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u8_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vaddq_u8(
            create_uint8x16_t_from([0, 255, 2, 253, 4, 251, 6, 249, 0, 255, 2, 253, 4, 251, 6, 249]),
            create_uint8x16_t_from([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]),
        ));
        check_array_equality(&result, &[10, 8, 14, 4, 18, 0, 22, 252, 10, 8, 14, 4, 18, 0, 22, 252]).map_err(|e| crate::cpu::with_call(e, "vaddq_u8(create_uint8x16_t_from([0, 255, 2, 253, 4, 251, 6, 249, 0, 255, 2, 253, 4, 251, 6, 249]), create_uint8x16_t_from([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u8(create_random_uint8x16_t(), create_random_uint8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u8_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vaddq_u8(
            create_uint8x16_t_from([100, 200, 44, 144, 244, 88, 188, 32, 132, 232, 76, 176, 20, 120, 220, 64]),
            create_uint8x16_t_from([110, 210, 54, 154, 254, 98, 198, 42, 142, 242, 86, 186, 30, 130, 230, 74]),
        ));
        check_array_equality(&result, &[210, 154, 98, 42, 242, 186, 130, 74, 18, 218, 162, 106, 50, 250, 194, 138]).map_err(|e| crate::cpu::with_call(e, "vaddq_u8(create_uint8x16_t_from([100, 200, 44, 144, 244, 88, 188, 32, 132, 232, 76, 176, 20, 120, 220, 64]), create_uint8x16_t_from([110, 210, 54, 154, 254, 98, 198, 42, 142, 242, 86, 186, 30, 130, 230, 74]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u8(create_random_uint8x16_t(), create_random_uint8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u8_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vaddq_u8(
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
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_u8(create_uint8x16_t_from([u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN]), create_uint8x16_t_from([u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u8(create_random_uint8x16_t(), create_random_uint8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u8_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vaddq_u8(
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
        check_array_equality(&result, &[254, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254]).map_err(|e| crate::cpu::with_call(e, "vaddq_u8(create_uint8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]), create_uint8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u8(create_random_uint8x16_t(), create_random_uint8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u8_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vaddq_u8(
            create_uint8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create_uint8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_u8(create_uint8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create_uint8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u8(create_random_uint8x16_t(), create_random_uint8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u8_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vaddq_u8(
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
        check_array_equality(&result, &[254, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254]).map_err(|e| crate::cpu::with_call(e, "vaddq_u8(create_uint8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]), create_uint8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u8(create_random_uint8x16_t(), create_random_uint8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u8_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vaddq_u8(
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
        check_array_equality(&result, &[0, 254, 0, 254, 0, 254, 0, 254, 0, 254, 0, 254, 0, 254, 0, 254]).map_err(|e| crate::cpu::with_call(e, "vaddq_u8(create_uint8x16_t_from([u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX]), create_uint8x16_t_from([u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u8(create_random_uint8x16_t(), create_random_uint8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u8_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vaddq_u8(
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
        ));
        check_array_equality(&result, &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vaddq_u8(create_uint8x16_t_from([u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN]), create_uint8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u8(create_random_uint8x16_t(), create_random_uint8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_u8_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_uint8x16_t_to_u8_array(vaddq_u8(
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
        ));
        check_array_equality(&result, &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vaddq_u8(create_uint8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]), create_uint8x16_t_from([u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_u8(create_random_uint8x16_t(), create_random_uint8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p8() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly8x16_t_to_u8_array(vaddq_p8(
            create_poly8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
            create_poly8x16_t_from([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]),
        ));
        check_array_equality(&result, &[16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 48]).map_err(|e| crate::cpu::with_call(e, "vaddq_p8(create_poly8x16_t_from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]), create_poly8x16_t_from([17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p8(create_random_poly8x16_t(), create_random_poly8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p8_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly8x16_t_to_u8_array(vaddq_p8(
            create_poly8x16_t_from([0, 255, 2, 253, 4, 251, 6, 249, 0, 255, 2, 253, 4, 251, 6, 249]),
            create_poly8x16_t_from([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]),
        ));
        check_array_equality(&result, &[10, 246, 14, 250, 10, 254, 22, 250, 10, 246, 14, 250, 10, 254, 22, 250]).map_err(|e| crate::cpu::with_call(e, "vaddq_p8(create_poly8x16_t_from([0, 255, 2, 253, 4, 251, 6, 249, 0, 255, 2, 253, 4, 251, 6, 249]), create_poly8x16_t_from([10, 9, 12, 7, 14, 5, 16, 3, 10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p8(create_random_poly8x16_t(), create_random_poly8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p8_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly8x16_t_to_u8_array(vaddq_p8(
            create_poly8x16_t_from([100, 200, 44, 144, 244, 88, 188, 32, 132, 232, 76, 176, 20, 120, 220, 64]),
            create_poly8x16_t_from([110, 210, 54, 154, 254, 98, 198, 42, 142, 242, 86, 186, 30, 130, 230, 74]),
        ));
        check_array_equality(&result, &[10, 26, 26, 10, 10, 58, 122, 10, 10, 26, 26, 10, 10, 250, 58, 10]).map_err(|e| crate::cpu::with_call(e, "vaddq_p8(create_poly8x16_t_from([100, 200, 44, 144, 244, 88, 188, 32, 132, 232, 76, 176, 20, 120, 220, 64]), create_poly8x16_t_from([110, 210, 54, 154, 254, 98, 198, 42, 142, 242, 86, 186, 30, 130, 230, 74]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p8(create_random_poly8x16_t(), create_random_poly8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p8_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly8x16_t_to_u8_array(vaddq_p8(
            create_poly8x16_t_from([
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
            create_poly8x16_t_from([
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
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_p8(create_poly8x16_t_from([u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN]), create_poly8x16_t_from([u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p8(create_random_poly8x16_t(), create_random_poly8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p8_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly8x16_t_to_u8_array(vaddq_p8(
            create_poly8x16_t_from([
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
            create_poly8x16_t_from([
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
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_p8(create_poly8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]), create_poly8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p8(create_random_poly8x16_t(), create_random_poly8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p8_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly8x16_t_to_u8_array(vaddq_p8(
            create_poly8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            create_poly8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_p8(create_poly8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), create_poly8x16_t_from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p8(create_random_poly8x16_t(), create_random_poly8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p8_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly8x16_t_to_u8_array(vaddq_p8(
            create_poly8x16_t_from([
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
            create_poly8x16_t_from([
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
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_p8(create_poly8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]), create_poly8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p8(create_random_poly8x16_t(), create_random_poly8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p8_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly8x16_t_to_u8_array(vaddq_p8(
            create_poly8x16_t_from([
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
            create_poly8x16_t_from([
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
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_p8(create_poly8x16_t_from([u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX]), create_poly8x16_t_from([u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX, u8::MIN, u8::MAX, 0, u8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p8(create_random_poly8x16_t(), create_random_poly8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p8_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly8x16_t_to_u8_array(vaddq_p8(
            create_poly8x16_t_from([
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
            create_poly8x16_t_from([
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
        check_array_equality(&result, &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vaddq_p8(create_poly8x16_t_from([u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN]), create_poly8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p8(create_random_poly8x16_t(), create_random_poly8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p8_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly8x16_t_to_u8_array(vaddq_p8(
            create_poly8x16_t_from([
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
            create_poly8x16_t_from([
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
        check_array_equality(&result, &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]).map_err(|e| crate::cpu::with_call(e, "vaddq_p8(create_poly8x16_t_from([u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX, u8::MAX]), create_poly8x16_t_from([u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN, u8::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p8(create_random_poly8x16_t(), create_random_poly8x16_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p16() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly16x8_t_to_u16_array(vaddq_p16(
            create_poly16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]),
            create_poly16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]),
        ));
        check_array_equality(&result, &[8, 8, 8, 8, 8, 8, 8, 24]).map_err(|e| crate::cpu::with_call(e, "vaddq_p16(create_poly16x8_t_from([1, 2, 3, 4, 5, 6, 7, 8]), create_poly16x8_t_from([9, 10, 11, 12, 13, 14, 15, 16]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p16(create_random_poly16x8_t(), create_random_poly16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p16_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly16x8_t_to_u16_array(vaddq_p16(
            create_poly16x8_t_from([0, 65535, 2, 65533, 4, 65531, 6, 65529]),
            create_poly16x8_t_from([10, 9, 12, 7, 14, 5, 16, 3]),
        ));
        check_array_equality(&result, &[10, 65526, 14, 65530, 10, 65534, 22, 65530]).map_err(|e| crate::cpu::with_call(e, "vaddq_p16(create_poly16x8_t_from([0, 65535, 2, 65533, 4, 65531, 6, 65529]), create_poly16x8_t_from([10, 9, 12, 7, 14, 5, 16, 3]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p16(create_random_poly16x8_t(), create_random_poly16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p16_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly16x8_t_to_u16_array(vaddq_p16(
            create_poly16x8_t_from([100, 200, 300, 400, 500, 600, 700, 800]),
            create_poly16x8_t_from([110, 210, 310, 410, 510, 610, 710, 810]),
        ));
        check_array_equality(&result, &[10, 26, 26, 10, 10, 58, 122, 10]).map_err(|e| crate::cpu::with_call(e, "vaddq_p16(create_poly16x8_t_from([100, 200, 300, 400, 500, 600, 700, 800]), create_poly16x8_t_from([110, 210, 310, 410, 510, 610, 710, 810]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p16(create_random_poly16x8_t(), create_random_poly16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p16_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly16x8_t_to_u16_array(vaddq_p16(
            create_poly16x8_t_from([
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
            ]),
            create_poly16x8_t_from([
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
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_p16(create_poly16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]), create_poly16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p16(create_random_poly16x8_t(), create_random_poly16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p16_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly16x8_t_to_u16_array(vaddq_p16(
            create_poly16x8_t_from([
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
            ]),
            create_poly16x8_t_from([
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
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_p16(create_poly16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_poly16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p16(create_random_poly16x8_t(), create_random_poly16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p16_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly16x8_t_to_u16_array(vaddq_p16(
            create_poly16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
            create_poly16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_p16(create_poly16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]), create_poly16x8_t_from([0, 0, 0, 0, 0, 0, 0, 0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p16(create_random_poly16x8_t(), create_random_poly16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p16_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly16x8_t_to_u16_array(vaddq_p16(
            create_poly16x8_t_from([
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
            ]),
            create_poly16x8_t_from([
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
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_p16(create_poly16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_poly16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p16(create_random_poly16x8_t(), create_random_poly16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p16_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly16x8_t_to_u16_array(vaddq_p16(
            create_poly16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]),
            create_poly16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]),
        ));
        check_array_equality(&result, &[0, 0, 0, 0, 0, 0, 0, 0]).map_err(|e| crate::cpu::with_call(e, "vaddq_p16(create_poly16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]), create_poly16x8_t_from([u16::MIN, u16::MAX, 0, u16::MAX, u16::MIN, u16::MAX, 0, u16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p16(create_random_poly16x8_t(), create_random_poly16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p16_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly16x8_t_to_u16_array(vaddq_p16(
            create_poly16x8_t_from([
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
                u16::MIN,
            ]),
            create_poly16x8_t_from([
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
        check_array_equality(&result, &[65535, 65535, 65535, 65535, 65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vaddq_p16(create_poly16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]), create_poly16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p16(create_random_poly16x8_t(), create_random_poly16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p16_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly16x8_t_to_u16_array(vaddq_p16(
            create_poly16x8_t_from([
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
                u16::MAX,
            ]),
            create_poly16x8_t_from([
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
        check_array_equality(&result, &[65535, 65535, 65535, 65535, 65535, 65535, 65535, 65535]).map_err(|e| crate::cpu::with_call(e, "vaddq_p16(create_poly16x8_t_from([u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX, u16::MAX]), create_poly16x8_t_from([u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN, u16::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p16(create_random_poly16x8_t(), create_random_poly16x8_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p64() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly64x2_t_to_u64_array(vaddq_p64(
            create_poly64x2_t_from([1, 2]),
            create_poly64x2_t_from([3, 4]),
        ));
        check_array_equality(&result, &[2, 6]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_p64(create_poly64x2_t_from([1, 2]), create_poly64x2_t_from([3, 4]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p64(create_random_poly64x2_t(), create_random_poly64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p64_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly64x2_t_to_u64_array(vaddq_p64(
            create_poly64x2_t_from([0, 18446744073709551615]),
            create_poly64x2_t_from([10, 9]),
        ));
        check_array_equality(&result, &[10, 18446744073709551606]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_p64(create_poly64x2_t_from([0, 18446744073709551615]), create_poly64x2_t_from([10, 9]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p64(create_random_poly64x2_t(), create_random_poly64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p64_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly64x2_t_to_u64_array(vaddq_p64(
            create_poly64x2_t_from([100, 200]),
            create_poly64x2_t_from([110, 210]),
        ));
        check_array_equality(&result, &[10, 26]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_p64(create_poly64x2_t_from([100, 200]), create_poly64x2_t_from([110, 210]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p64(create_random_poly64x2_t(), create_random_poly64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p64_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly64x2_t_to_u64_array(vaddq_p64(
            create_poly64x2_t_from([u64::MIN, u64::MIN]),
            create_poly64x2_t_from([u64::MIN, u64::MIN]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_p64(create_poly64x2_t_from([u64::MIN, u64::MIN]), create_poly64x2_t_from([u64::MIN, u64::MIN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p64(create_random_poly64x2_t(), create_random_poly64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p64_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly64x2_t_to_u64_array(vaddq_p64(
            create_poly64x2_t_from([u64::MAX, u64::MAX]),
            create_poly64x2_t_from([u64::MAX, u64::MAX]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_p64(create_poly64x2_t_from([u64::MAX, u64::MAX]), create_poly64x2_t_from([u64::MAX, u64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p64(create_random_poly64x2_t(), create_random_poly64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p64_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly64x2_t_to_u64_array(vaddq_p64(
            create_poly64x2_t_from([0, 0]),
            create_poly64x2_t_from([0, 0]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_p64(create_poly64x2_t_from([0, 0]), create_poly64x2_t_from([0, 0]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p64(create_random_poly64x2_t(), create_random_poly64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p64_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly64x2_t_to_u64_array(vaddq_p64(
            create_poly64x2_t_from([u64::MAX, u64::MAX]),
            create_poly64x2_t_from([u64::MAX, u64::MAX]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_p64(create_poly64x2_t_from([u64::MAX, u64::MAX]), create_poly64x2_t_from([u64::MAX, u64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p64(create_random_poly64x2_t(), create_random_poly64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p64_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly64x2_t_to_u64_array(vaddq_p64(
            create_poly64x2_t_from([u64::MIN, u64::MAX]),
            create_poly64x2_t_from([u64::MIN, u64::MAX]),
        ));
        check_array_equality(&result, &[0, 0]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_p64(create_poly64x2_t_from([u64::MIN, u64::MAX]), create_poly64x2_t_from([u64::MIN, u64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p64(create_random_poly64x2_t(), create_random_poly64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p64_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly64x2_t_to_u64_array(vaddq_p64(
            create_poly64x2_t_from([u64::MIN, u64::MIN]),
            create_poly64x2_t_from([u64::MAX, u64::MAX]),
        ));
        check_array_equality(&result, &[18446744073709551615, 18446744073709551615]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_p64(create_poly64x2_t_from([u64::MIN, u64::MIN]), create_poly64x2_t_from([u64::MAX, u64::MAX]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p64(create_random_poly64x2_t(), create_random_poly64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p64_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_poly64x2_t_to_u64_array(vaddq_p64(
            create_poly64x2_t_from([u64::MAX, u64::MAX]),
            create_poly64x2_t_from([u64::MIN, u64::MIN]),
        ));
        check_array_equality(&result, &[18446744073709551615, 18446744073709551615]).map_err(|e| {
            crate::cpu::with_call(
                e,
                "vaddq_p64(create_poly64x2_t_from([u64::MAX, u64::MAX]), create_poly64x2_t_from([u64::MIN, u64::MIN]))",
            )
        })?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p64(create_random_poly64x2_t(), create_random_poly64x2_t());
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_arm_shared_neon_vaddq_p128() -> Result<Verdict, String> {
    unsafe {
        let result = vaddq_p128(1u128, 2u128);
        check_int_equality(result, 3).map_err(|e| crate::cpu::with_call(e, "vaddq_p128(1u128, 2u128)"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vaddq_p128(rand::random::<u128>(), rand::random::<u128>());
        });
        Ok(Verdict::Checked)
    }
}
