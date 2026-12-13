use std::arch::aarch64::*;

#[allow(unused_imports)]
use crate::cpu::Verdict;
#[allow(unused_imports)]
use crate::cpu::common::arm::*;
#[allow(unused_imports)]
use crate::cpu::common::sve::*;
#[allow(unused_imports)]
use crate::cpu::common::{check_array_equality, check_float_array_equality, check_float_equality, check_int_equality};

pub(super) fn test_aarch64_neon_vmlsq_f64() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float64x2_t_to_f64_array(vmlsq_f64(
            create_float64x2_t_from([1.0, 2.0]),
            create_float64x2_t_from([3.0, 4.0]),
            create_float64x2_t_from([5.0, 6.0]),
        ));
        check_float_array_equality(&result, &[-14.0, -22.0]).map_err(|e| crate::cpu::with_call(e, "vmlsq_f64(create_float64x2_t_from([1.0, 2.0]), create_float64x2_t_from([3.0, 4.0]), create_float64x2_t_from([5.0, 6.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vmlsq_f64(
                create_random_float64x2_t(),
                create_random_float64x2_t(),
                create_random_float64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_neon_vmlsq_f64_normal2() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float64x2_t_to_f64_array(vmlsq_f64(
            create_float64x2_t_from([0.0f64, -1.0f64]),
            create_float64x2_t_from([10.0f64, 9.0f64]),
            create_float64x2_t_from([20.0f64, 19.0f64]),
        ));
        check_float_array_equality(&result, &[-200.0, -172.0]).map_err(|e| crate::cpu::with_call(e, "vmlsq_f64(create_float64x2_t_from([0.0f64, -1.0f64]), create_float64x2_t_from([10.0f64, 9.0f64]), create_float64x2_t_from([20.0f64, 19.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vmlsq_f64(
                create_random_float64x2_t(),
                create_random_float64x2_t(),
                create_random_float64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_neon_vmlsq_f64_normal3() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float64x2_t_to_f64_array(vmlsq_f64(
            create_float64x2_t_from([100.0f64, 200.0f64]),
            create_float64x2_t_from([110.0f64, 210.0f64]),
            create_float64x2_t_from([120.0f64, 220.0f64]),
        ));
        check_float_array_equality(&result, &[-13100.0, -46000.0]).map_err(|e| crate::cpu::with_call(e, "vmlsq_f64(create_float64x2_t_from([100.0f64, 200.0f64]), create_float64x2_t_from([110.0f64, 210.0f64]), create_float64x2_t_from([120.0f64, 220.0f64]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vmlsq_f64(
                create_random_float64x2_t(),
                create_random_float64x2_t(),
                create_random_float64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_neon_vmlsq_f64_boundary_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float64x2_t_to_f64_array(vmlsq_f64(
            create_float64x2_t_from([f64::MIN, f64::MIN]),
            create_float64x2_t_from([f64::MIN, f64::MIN]),
            create_float64x2_t_from([f64::MIN, f64::MIN]),
        ));
        check_float_array_equality(&result, &[-f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "vmlsq_f64(create_float64x2_t_from([f64::MIN, f64::MIN]), create_float64x2_t_from([f64::MIN, f64::MIN]), create_float64x2_t_from([f64::MIN, f64::MIN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vmlsq_f64(
                create_random_float64x2_t(),
                create_random_float64x2_t(),
                create_random_float64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_neon_vmlsq_f64_boundary_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float64x2_t_to_f64_array(vmlsq_f64(
            create_float64x2_t_from([f64::MAX, f64::MAX]),
            create_float64x2_t_from([f64::MAX, f64::MAX]),
            create_float64x2_t_from([f64::MAX, f64::MAX]),
        ));
        check_float_array_equality(&result, &[-f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "vmlsq_f64(create_float64x2_t_from([f64::MAX, f64::MAX]), create_float64x2_t_from([f64::MAX, f64::MAX]), create_float64x2_t_from([f64::MAX, f64::MAX]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vmlsq_f64(
                create_random_float64x2_t(),
                create_random_float64x2_t(),
                create_random_float64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_neon_vmlsq_f64_boundary_zero() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float64x2_t_to_f64_array(vmlsq_f64(
            create_float64x2_t_from([0.0, 0.0]),
            create_float64x2_t_from([0.0, 0.0]),
            create_float64x2_t_from([0.0, 0.0]),
        ));
        check_float_array_equality(&result, &[0.0, 0.0]).map_err(|e| crate::cpu::with_call(e, "vmlsq_f64(create_float64x2_t_from([0.0, 0.0]), create_float64x2_t_from([0.0, 0.0]), create_float64x2_t_from([0.0, 0.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vmlsq_f64(
                create_random_float64x2_t(),
                create_random_float64x2_t(),
                create_random_float64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_neon_vmlsq_f64_boundary_allones() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float64x2_t_to_f64_array(vmlsq_f64(
            create_float64x2_t_from([f64::NAN, f64::NAN]),
            create_float64x2_t_from([f64::NAN, f64::NAN]),
            create_float64x2_t_from([f64::NAN, f64::NAN]),
        ));
        check_float_array_equality(&result, &[f64::NAN, f64::NAN]).map_err(|e| crate::cpu::with_call(e, "vmlsq_f64(create_float64x2_t_from([f64::NAN, f64::NAN]), create_float64x2_t_from([f64::NAN, f64::NAN]), create_float64x2_t_from([f64::NAN, f64::NAN]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vmlsq_f64(
                create_random_float64x2_t(),
                create_random_float64x2_t(),
                create_random_float64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_neon_vmlsq_f64_boundary_mixed() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float64x2_t_to_f64_array(vmlsq_f64(
            create_float64x2_t_from([f64::INFINITY, f64::NEG_INFINITY]),
            create_float64x2_t_from([f64::INFINITY, f64::NEG_INFINITY]),
            create_float64x2_t_from([f64::INFINITY, f64::NEG_INFINITY]),
        ));
        check_float_array_equality(&result, &[f64::NAN, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "vmlsq_f64(create_float64x2_t_from([f64::INFINITY, f64::NEG_INFINITY]), create_float64x2_t_from([f64::INFINITY, f64::NEG_INFINITY]), create_float64x2_t_from([f64::INFINITY, f64::NEG_INFINITY]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vmlsq_f64(
                create_random_float64x2_t(),
                create_random_float64x2_t(),
                create_random_float64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_neon_vmlsq_f64_asym_min_max() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float64x2_t_to_f64_array(vmlsq_f64(
            create_float64x2_t_from([f64::MIN, f64::MIN]),
            create_float64x2_t_from([f64::MAX, f64::MAX]),
            create_float64x2_t_from([1.0, 2.0]),
        ));
        check_float_array_equality(&result, &[-f64::INFINITY, -f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "vmlsq_f64(create_float64x2_t_from([f64::MIN, f64::MIN]), create_float64x2_t_from([f64::MAX, f64::MAX]), create_float64x2_t_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vmlsq_f64(
                create_random_float64x2_t(),
                create_random_float64x2_t(),
                create_random_float64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}

pub(super) fn test_aarch64_neon_vmlsq_f64_asym_max_min() -> Result<Verdict, String> {
    unsafe {
        let result = unpack_float64x2_t_to_f64_array(vmlsq_f64(
            create_float64x2_t_from([f64::MAX, f64::MAX]),
            create_float64x2_t_from([f64::MIN, f64::MIN]),
            create_float64x2_t_from([1.0, 2.0]),
        ));
        check_float_array_equality(&result, &[f64::INFINITY, f64::INFINITY]).map_err(|e| crate::cpu::with_call(e, "vmlsq_f64(create_float64x2_t_from([f64::MAX, f64::MAX]), create_float64x2_t_from([f64::MIN, f64::MIN]), create_float64x2_t_from([1.0, 2.0]))"))?;

        crate::cpu::fuzz(&mut || {
            let _ = vmlsq_f64(
                create_random_float64x2_t(),
                create_random_float64x2_t(),
                create_random_float64x2_t(),
            );
        });
        Ok(Verdict::Checked)
    }
}
