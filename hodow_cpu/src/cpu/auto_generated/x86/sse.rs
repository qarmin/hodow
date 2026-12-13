mod add;
mod and;
mod andnot;
mod cmpeq;
mod cmpge;
mod cmpgt;
mod cmple;
mod cmplt;
mod cmpneq;
mod cmpnge;
mod cmpngt;
mod cmpnle;
mod cmpnlt;
mod cmpord;
mod cmpunord;
mod comieq;
mod comige;
mod comigt;
mod comile;
mod comilt;
mod comineq;
mod cvt;
mod cvtsi32;
mod cvtss;
mod cvtt;
mod cvttss;
mod div;
mod load;
mod load1;
mod loadr;
mod loadu;
mod max;
mod min;
mod move_;
mod movehl;
mod movelh;
mod movemask;
mod mul;
mod or;
mod prefetch;
mod rcp;
mod rsqrt;
mod set;
mod set1;
mod setr;
mod setzero;
mod sfence;
mod shuffle;
mod sqrt;
mod store;
mod store1;
mod storer;
mod storeu;
mod stream;
mod sub;
mod ucomieq;
mod ucomige;
mod ucomigt;
mod ucomile;
mod ucomilt;
mod ucomineq;
mod undefined;
mod unpackhi;
mod unpacklo;
mod xor;

use crate::cpu::auto_generated::x86::sse::add::*;
use crate::cpu::auto_generated::x86::sse::and::*;
use crate::cpu::auto_generated::x86::sse::andnot::*;
use crate::cpu::auto_generated::x86::sse::cmpeq::*;
use crate::cpu::auto_generated::x86::sse::cmpge::*;
use crate::cpu::auto_generated::x86::sse::cmpgt::*;
use crate::cpu::auto_generated::x86::sse::cmple::*;
use crate::cpu::auto_generated::x86::sse::cmplt::*;
use crate::cpu::auto_generated::x86::sse::cmpneq::*;
use crate::cpu::auto_generated::x86::sse::cmpnge::*;
use crate::cpu::auto_generated::x86::sse::cmpngt::*;
use crate::cpu::auto_generated::x86::sse::cmpnle::*;
use crate::cpu::auto_generated::x86::sse::cmpnlt::*;
use crate::cpu::auto_generated::x86::sse::cmpord::*;
use crate::cpu::auto_generated::x86::sse::cmpunord::*;
use crate::cpu::auto_generated::x86::sse::comieq::*;
use crate::cpu::auto_generated::x86::sse::comige::*;
use crate::cpu::auto_generated::x86::sse::comigt::*;
use crate::cpu::auto_generated::x86::sse::comile::*;
use crate::cpu::auto_generated::x86::sse::comilt::*;
use crate::cpu::auto_generated::x86::sse::comineq::*;
use crate::cpu::auto_generated::x86::sse::cvt::*;
use crate::cpu::auto_generated::x86::sse::cvtsi32::*;
use crate::cpu::auto_generated::x86::sse::cvtss::*;
use crate::cpu::auto_generated::x86::sse::cvtt::*;
use crate::cpu::auto_generated::x86::sse::cvttss::*;
use crate::cpu::auto_generated::x86::sse::div::*;
use crate::cpu::auto_generated::x86::sse::load::*;
use crate::cpu::auto_generated::x86::sse::load1::*;
use crate::cpu::auto_generated::x86::sse::loadr::*;
use crate::cpu::auto_generated::x86::sse::loadu::*;
use crate::cpu::auto_generated::x86::sse::max::*;
use crate::cpu::auto_generated::x86::sse::min::*;
use crate::cpu::auto_generated::x86::sse::move_::*;
use crate::cpu::auto_generated::x86::sse::movehl::*;
use crate::cpu::auto_generated::x86::sse::movelh::*;
use crate::cpu::auto_generated::x86::sse::movemask::*;
use crate::cpu::auto_generated::x86::sse::mul::*;
use crate::cpu::auto_generated::x86::sse::or::*;
use crate::cpu::auto_generated::x86::sse::prefetch::*;
use crate::cpu::auto_generated::x86::sse::rcp::*;
use crate::cpu::auto_generated::x86::sse::rsqrt::*;
use crate::cpu::auto_generated::x86::sse::set::*;
use crate::cpu::auto_generated::x86::sse::set1::*;
use crate::cpu::auto_generated::x86::sse::setr::*;
use crate::cpu::auto_generated::x86::sse::setzero::*;
use crate::cpu::auto_generated::x86::sse::sfence::*;
use crate::cpu::auto_generated::x86::sse::shuffle::*;
use crate::cpu::auto_generated::x86::sse::sqrt::*;
use crate::cpu::auto_generated::x86::sse::store::*;
use crate::cpu::auto_generated::x86::sse::store1::*;
use crate::cpu::auto_generated::x86::sse::storer::*;
use crate::cpu::auto_generated::x86::sse::storeu::*;
use crate::cpu::auto_generated::x86::sse::stream::*;
use crate::cpu::auto_generated::x86::sse::sub::*;
use crate::cpu::auto_generated::x86::sse::ucomieq::*;
use crate::cpu::auto_generated::x86::sse::ucomige::*;
use crate::cpu::auto_generated::x86::sse::ucomigt::*;
use crate::cpu::auto_generated::x86::sse::ucomile::*;
use crate::cpu::auto_generated::x86::sse::ucomilt::*;
use crate::cpu::auto_generated::x86::sse::ucomineq::*;
use crate::cpu::auto_generated::x86::sse::undefined::*;
use crate::cpu::auto_generated::x86::sse::unpackhi::*;
use crate::cpu::auto_generated::x86::sse::unpacklo::*;
use crate::cpu::auto_generated::x86::sse::xor::*;

use crate::cpu::{ExtensionTest, TestFunction};

#[allow(non_camel_case_types)]
pub struct SSE;

impl ExtensionTest for SSE {
    fn get_name() -> &'static str {
        "x86::SSE"
    }

    fn get_tests() -> &'static [(TestFunction, &'static str)] {
        &[
            (test_x86_sse_mm_add_ss, "test_x86_sse_mm_add_ss"),
            (test_x86_sse_mm_add_ss_normal2, "test_x86_sse_mm_add_ss_normal2"),
            (test_x86_sse_mm_add_ss_normal3, "test_x86_sse_mm_add_ss_normal3"),
            (
                test_x86_sse_mm_add_ss_boundary_min,
                "test_x86_sse_mm_add_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_add_ss_boundary_max,
                "test_x86_sse_mm_add_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_add_ss_boundary_zero,
                "test_x86_sse_mm_add_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_add_ss_boundary_allones,
                "test_x86_sse_mm_add_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_add_ss_boundary_mixed,
                "test_x86_sse_mm_add_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_add_ss_asym_min_max,
                "test_x86_sse_mm_add_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_add_ss_asym_max_min,
                "test_x86_sse_mm_add_ss_asym_max_min",
            ),
            (test_x86_sse_mm_add_ps, "test_x86_sse_mm_add_ps"),
            (test_x86_sse_mm_add_ps_normal2, "test_x86_sse_mm_add_ps_normal2"),
            (test_x86_sse_mm_add_ps_normal3, "test_x86_sse_mm_add_ps_normal3"),
            (
                test_x86_sse_mm_add_ps_boundary_min,
                "test_x86_sse_mm_add_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_add_ps_boundary_max,
                "test_x86_sse_mm_add_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_add_ps_boundary_zero,
                "test_x86_sse_mm_add_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_add_ps_boundary_allones,
                "test_x86_sse_mm_add_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_add_ps_boundary_mixed,
                "test_x86_sse_mm_add_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_add_ps_asym_min_max,
                "test_x86_sse_mm_add_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_add_ps_asym_max_min,
                "test_x86_sse_mm_add_ps_asym_max_min",
            ),
            (
                test_x86_sse_mm_add_ps_prop_commutative,
                "test_x86_sse_mm_add_ps_prop_commutative",
            ),
            (
                test_x86_sse_mm_add_ps_prop_identity,
                "test_x86_sse_mm_add_ps_prop_identity",
            ),
            (test_x86_sse_mm_sub_ss, "test_x86_sse_mm_sub_ss"),
            (test_x86_sse_mm_sub_ss_normal2, "test_x86_sse_mm_sub_ss_normal2"),
            (test_x86_sse_mm_sub_ss_normal3, "test_x86_sse_mm_sub_ss_normal3"),
            (
                test_x86_sse_mm_sub_ss_boundary_min,
                "test_x86_sse_mm_sub_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_sub_ss_boundary_max,
                "test_x86_sse_mm_sub_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_sub_ss_boundary_zero,
                "test_x86_sse_mm_sub_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_sub_ss_boundary_allones,
                "test_x86_sse_mm_sub_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_sub_ss_boundary_mixed,
                "test_x86_sse_mm_sub_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_sub_ss_asym_min_max,
                "test_x86_sse_mm_sub_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_sub_ss_asym_max_min,
                "test_x86_sse_mm_sub_ss_asym_max_min",
            ),
            (test_x86_sse_mm_sub_ps, "test_x86_sse_mm_sub_ps"),
            (test_x86_sse_mm_sub_ps_normal2, "test_x86_sse_mm_sub_ps_normal2"),
            (test_x86_sse_mm_sub_ps_normal3, "test_x86_sse_mm_sub_ps_normal3"),
            (
                test_x86_sse_mm_sub_ps_boundary_min,
                "test_x86_sse_mm_sub_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_sub_ps_boundary_max,
                "test_x86_sse_mm_sub_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_sub_ps_boundary_zero,
                "test_x86_sse_mm_sub_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_sub_ps_boundary_allones,
                "test_x86_sse_mm_sub_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_sub_ps_boundary_mixed,
                "test_x86_sse_mm_sub_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_sub_ps_asym_min_max,
                "test_x86_sse_mm_sub_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_sub_ps_asym_max_min,
                "test_x86_sse_mm_sub_ps_asym_max_min",
            ),
            (
                test_x86_sse_mm_sub_ps_prop_self_zero,
                "test_x86_sse_mm_sub_ps_prop_self_zero",
            ),
            (test_x86_sse_mm_mul_ss, "test_x86_sse_mm_mul_ss"),
            (test_x86_sse_mm_mul_ss_normal2, "test_x86_sse_mm_mul_ss_normal2"),
            (test_x86_sse_mm_mul_ss_normal3, "test_x86_sse_mm_mul_ss_normal3"),
            (
                test_x86_sse_mm_mul_ss_boundary_min,
                "test_x86_sse_mm_mul_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_mul_ss_boundary_max,
                "test_x86_sse_mm_mul_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_mul_ss_boundary_zero,
                "test_x86_sse_mm_mul_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_mul_ss_boundary_allones,
                "test_x86_sse_mm_mul_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_mul_ss_boundary_mixed,
                "test_x86_sse_mm_mul_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_mul_ss_asym_min_max,
                "test_x86_sse_mm_mul_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_mul_ss_asym_max_min,
                "test_x86_sse_mm_mul_ss_asym_max_min",
            ),
            (test_x86_sse_mm_mul_ps, "test_x86_sse_mm_mul_ps"),
            (test_x86_sse_mm_mul_ps_normal2, "test_x86_sse_mm_mul_ps_normal2"),
            (test_x86_sse_mm_mul_ps_normal3, "test_x86_sse_mm_mul_ps_normal3"),
            (
                test_x86_sse_mm_mul_ps_boundary_min,
                "test_x86_sse_mm_mul_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_mul_ps_boundary_max,
                "test_x86_sse_mm_mul_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_mul_ps_boundary_zero,
                "test_x86_sse_mm_mul_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_mul_ps_boundary_allones,
                "test_x86_sse_mm_mul_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_mul_ps_boundary_mixed,
                "test_x86_sse_mm_mul_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_mul_ps_asym_min_max,
                "test_x86_sse_mm_mul_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_mul_ps_asym_max_min,
                "test_x86_sse_mm_mul_ps_asym_max_min",
            ),
            (test_x86_sse_mm_div_ss, "test_x86_sse_mm_div_ss"),
            (test_x86_sse_mm_div_ss_normal2, "test_x86_sse_mm_div_ss_normal2"),
            (test_x86_sse_mm_div_ss_normal3, "test_x86_sse_mm_div_ss_normal3"),
            (
                test_x86_sse_mm_div_ss_boundary_min,
                "test_x86_sse_mm_div_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_div_ss_boundary_max,
                "test_x86_sse_mm_div_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_div_ss_boundary_zero,
                "test_x86_sse_mm_div_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_div_ss_boundary_allones,
                "test_x86_sse_mm_div_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_div_ss_boundary_mixed,
                "test_x86_sse_mm_div_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_div_ss_asym_min_max,
                "test_x86_sse_mm_div_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_div_ss_asym_max_min,
                "test_x86_sse_mm_div_ss_asym_max_min",
            ),
            (test_x86_sse_mm_div_ps, "test_x86_sse_mm_div_ps"),
            (test_x86_sse_mm_div_ps_normal2, "test_x86_sse_mm_div_ps_normal2"),
            (test_x86_sse_mm_div_ps_normal3, "test_x86_sse_mm_div_ps_normal3"),
            (
                test_x86_sse_mm_div_ps_boundary_min,
                "test_x86_sse_mm_div_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_div_ps_boundary_max,
                "test_x86_sse_mm_div_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_div_ps_boundary_zero,
                "test_x86_sse_mm_div_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_div_ps_boundary_allones,
                "test_x86_sse_mm_div_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_div_ps_boundary_mixed,
                "test_x86_sse_mm_div_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_div_ps_asym_min_max,
                "test_x86_sse_mm_div_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_div_ps_asym_max_min,
                "test_x86_sse_mm_div_ps_asym_max_min",
            ),
            (test_x86_sse_mm_sqrt_ss, "test_x86_sse_mm_sqrt_ss"),
            (test_x86_sse_mm_sqrt_ss_normal2, "test_x86_sse_mm_sqrt_ss_normal2"),
            (test_x86_sse_mm_sqrt_ss_normal3, "test_x86_sse_mm_sqrt_ss_normal3"),
            (
                test_x86_sse_mm_sqrt_ss_boundary_min,
                "test_x86_sse_mm_sqrt_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_sqrt_ss_boundary_max,
                "test_x86_sse_mm_sqrt_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_sqrt_ss_boundary_zero,
                "test_x86_sse_mm_sqrt_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_sqrt_ss_boundary_allones,
                "test_x86_sse_mm_sqrt_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_sqrt_ss_boundary_mixed,
                "test_x86_sse_mm_sqrt_ss_boundary_mixed",
            ),
            (test_x86_sse_mm_sqrt_ps, "test_x86_sse_mm_sqrt_ps"),
            (test_x86_sse_mm_sqrt_ps_normal2, "test_x86_sse_mm_sqrt_ps_normal2"),
            (test_x86_sse_mm_sqrt_ps_normal3, "test_x86_sse_mm_sqrt_ps_normal3"),
            (
                test_x86_sse_mm_sqrt_ps_boundary_min,
                "test_x86_sse_mm_sqrt_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_sqrt_ps_boundary_max,
                "test_x86_sse_mm_sqrt_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_sqrt_ps_boundary_zero,
                "test_x86_sse_mm_sqrt_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_sqrt_ps_boundary_allones,
                "test_x86_sse_mm_sqrt_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_sqrt_ps_boundary_mixed,
                "test_x86_sse_mm_sqrt_ps_boundary_mixed",
            ),
            (test_x86_sse_mm_rcp_ss, "test_x86_sse_mm_rcp_ss"),
            (test_x86_sse_mm_rcp_ss_normal2, "test_x86_sse_mm_rcp_ss_normal2"),
            (test_x86_sse_mm_rcp_ss_normal3, "test_x86_sse_mm_rcp_ss_normal3"),
            (
                test_x86_sse_mm_rcp_ss_boundary_min,
                "test_x86_sse_mm_rcp_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_rcp_ss_boundary_max,
                "test_x86_sse_mm_rcp_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_rcp_ss_boundary_zero,
                "test_x86_sse_mm_rcp_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_rcp_ss_boundary_allones,
                "test_x86_sse_mm_rcp_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_rcp_ss_boundary_mixed,
                "test_x86_sse_mm_rcp_ss_boundary_mixed",
            ),
            (test_x86_sse_mm_rcp_ps, "test_x86_sse_mm_rcp_ps"),
            (test_x86_sse_mm_rcp_ps_normal2, "test_x86_sse_mm_rcp_ps_normal2"),
            (test_x86_sse_mm_rcp_ps_normal3, "test_x86_sse_mm_rcp_ps_normal3"),
            (
                test_x86_sse_mm_rcp_ps_boundary_min,
                "test_x86_sse_mm_rcp_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_rcp_ps_boundary_max,
                "test_x86_sse_mm_rcp_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_rcp_ps_boundary_zero,
                "test_x86_sse_mm_rcp_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_rcp_ps_boundary_allones,
                "test_x86_sse_mm_rcp_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_rcp_ps_boundary_mixed,
                "test_x86_sse_mm_rcp_ps_boundary_mixed",
            ),
            (test_x86_sse_mm_rsqrt_ss, "test_x86_sse_mm_rsqrt_ss"),
            (test_x86_sse_mm_rsqrt_ss_normal2, "test_x86_sse_mm_rsqrt_ss_normal2"),
            (test_x86_sse_mm_rsqrt_ss_normal3, "test_x86_sse_mm_rsqrt_ss_normal3"),
            (
                test_x86_sse_mm_rsqrt_ss_boundary_min,
                "test_x86_sse_mm_rsqrt_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_rsqrt_ss_boundary_max,
                "test_x86_sse_mm_rsqrt_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_rsqrt_ss_boundary_zero,
                "test_x86_sse_mm_rsqrt_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_rsqrt_ss_boundary_allones,
                "test_x86_sse_mm_rsqrt_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_rsqrt_ss_boundary_mixed,
                "test_x86_sse_mm_rsqrt_ss_boundary_mixed",
            ),
            (test_x86_sse_mm_rsqrt_ps, "test_x86_sse_mm_rsqrt_ps"),
            (test_x86_sse_mm_rsqrt_ps_normal2, "test_x86_sse_mm_rsqrt_ps_normal2"),
            (test_x86_sse_mm_rsqrt_ps_normal3, "test_x86_sse_mm_rsqrt_ps_normal3"),
            (
                test_x86_sse_mm_rsqrt_ps_boundary_min,
                "test_x86_sse_mm_rsqrt_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_rsqrt_ps_boundary_max,
                "test_x86_sse_mm_rsqrt_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_rsqrt_ps_boundary_zero,
                "test_x86_sse_mm_rsqrt_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_rsqrt_ps_boundary_allones,
                "test_x86_sse_mm_rsqrt_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_rsqrt_ps_boundary_mixed,
                "test_x86_sse_mm_rsqrt_ps_boundary_mixed",
            ),
            (test_x86_sse_mm_min_ss, "test_x86_sse_mm_min_ss"),
            (test_x86_sse_mm_min_ss_normal2, "test_x86_sse_mm_min_ss_normal2"),
            (test_x86_sse_mm_min_ss_normal3, "test_x86_sse_mm_min_ss_normal3"),
            (
                test_x86_sse_mm_min_ss_boundary_min,
                "test_x86_sse_mm_min_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_min_ss_boundary_max,
                "test_x86_sse_mm_min_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_min_ss_boundary_zero,
                "test_x86_sse_mm_min_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_min_ss_boundary_allones,
                "test_x86_sse_mm_min_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_min_ss_boundary_mixed,
                "test_x86_sse_mm_min_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_min_ss_asym_min_max,
                "test_x86_sse_mm_min_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_min_ss_asym_max_min,
                "test_x86_sse_mm_min_ss_asym_max_min",
            ),
            (test_x86_sse_mm_min_ps, "test_x86_sse_mm_min_ps"),
            (test_x86_sse_mm_min_ps_normal2, "test_x86_sse_mm_min_ps_normal2"),
            (test_x86_sse_mm_min_ps_normal3, "test_x86_sse_mm_min_ps_normal3"),
            (
                test_x86_sse_mm_min_ps_boundary_min,
                "test_x86_sse_mm_min_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_min_ps_boundary_max,
                "test_x86_sse_mm_min_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_min_ps_boundary_zero,
                "test_x86_sse_mm_min_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_min_ps_boundary_allones,
                "test_x86_sse_mm_min_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_min_ps_boundary_mixed,
                "test_x86_sse_mm_min_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_min_ps_asym_min_max,
                "test_x86_sse_mm_min_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_min_ps_asym_max_min,
                "test_x86_sse_mm_min_ps_asym_max_min",
            ),
            (
                test_x86_sse_mm_min_ps_prop_commutative,
                "test_x86_sse_mm_min_ps_prop_commutative",
            ),
            (
                test_x86_sse_mm_min_ps_prop_idempotent,
                "test_x86_sse_mm_min_ps_prop_idempotent",
            ),
            (test_x86_sse_mm_max_ss, "test_x86_sse_mm_max_ss"),
            (test_x86_sse_mm_max_ss_normal2, "test_x86_sse_mm_max_ss_normal2"),
            (test_x86_sse_mm_max_ss_normal3, "test_x86_sse_mm_max_ss_normal3"),
            (
                test_x86_sse_mm_max_ss_boundary_min,
                "test_x86_sse_mm_max_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_max_ss_boundary_max,
                "test_x86_sse_mm_max_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_max_ss_boundary_zero,
                "test_x86_sse_mm_max_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_max_ss_boundary_allones,
                "test_x86_sse_mm_max_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_max_ss_boundary_mixed,
                "test_x86_sse_mm_max_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_max_ss_asym_min_max,
                "test_x86_sse_mm_max_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_max_ss_asym_max_min,
                "test_x86_sse_mm_max_ss_asym_max_min",
            ),
            (test_x86_sse_mm_max_ps, "test_x86_sse_mm_max_ps"),
            (test_x86_sse_mm_max_ps_normal2, "test_x86_sse_mm_max_ps_normal2"),
            (test_x86_sse_mm_max_ps_normal3, "test_x86_sse_mm_max_ps_normal3"),
            (
                test_x86_sse_mm_max_ps_boundary_min,
                "test_x86_sse_mm_max_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_max_ps_boundary_max,
                "test_x86_sse_mm_max_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_max_ps_boundary_zero,
                "test_x86_sse_mm_max_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_max_ps_boundary_allones,
                "test_x86_sse_mm_max_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_max_ps_boundary_mixed,
                "test_x86_sse_mm_max_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_max_ps_asym_min_max,
                "test_x86_sse_mm_max_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_max_ps_asym_max_min,
                "test_x86_sse_mm_max_ps_asym_max_min",
            ),
            (
                test_x86_sse_mm_max_ps_prop_commutative,
                "test_x86_sse_mm_max_ps_prop_commutative",
            ),
            (
                test_x86_sse_mm_max_ps_prop_idempotent,
                "test_x86_sse_mm_max_ps_prop_idempotent",
            ),
            (test_x86_sse_mm_and_ps, "test_x86_sse_mm_and_ps"),
            (test_x86_sse_mm_and_ps_normal2, "test_x86_sse_mm_and_ps_normal2"),
            (test_x86_sse_mm_and_ps_normal3, "test_x86_sse_mm_and_ps_normal3"),
            (
                test_x86_sse_mm_and_ps_boundary_min,
                "test_x86_sse_mm_and_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_and_ps_boundary_max,
                "test_x86_sse_mm_and_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_and_ps_boundary_zero,
                "test_x86_sse_mm_and_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_and_ps_boundary_allones,
                "test_x86_sse_mm_and_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_and_ps_boundary_mixed,
                "test_x86_sse_mm_and_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_and_ps_asym_min_max,
                "test_x86_sse_mm_and_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_and_ps_asym_max_min,
                "test_x86_sse_mm_and_ps_asym_max_min",
            ),
            (
                test_x86_sse_mm_and_ps_prop_commutative,
                "test_x86_sse_mm_and_ps_prop_commutative",
            ),
            (
                test_x86_sse_mm_and_ps_prop_idempotent,
                "test_x86_sse_mm_and_ps_prop_idempotent",
            ),
            (test_x86_sse_mm_andnot_ps, "test_x86_sse_mm_andnot_ps"),
            (test_x86_sse_mm_andnot_ps_normal2, "test_x86_sse_mm_andnot_ps_normal2"),
            (test_x86_sse_mm_andnot_ps_normal3, "test_x86_sse_mm_andnot_ps_normal3"),
            (
                test_x86_sse_mm_andnot_ps_boundary_min,
                "test_x86_sse_mm_andnot_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_andnot_ps_boundary_max,
                "test_x86_sse_mm_andnot_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_andnot_ps_boundary_zero,
                "test_x86_sse_mm_andnot_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_andnot_ps_boundary_allones,
                "test_x86_sse_mm_andnot_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_andnot_ps_boundary_mixed,
                "test_x86_sse_mm_andnot_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_andnot_ps_asym_min_max,
                "test_x86_sse_mm_andnot_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_andnot_ps_asym_max_min,
                "test_x86_sse_mm_andnot_ps_asym_max_min",
            ),
            (
                test_x86_sse_mm_andnot_ps_prop_self_zero,
                "test_x86_sse_mm_andnot_ps_prop_self_zero",
            ),
            (test_x86_sse_mm_or_ps, "test_x86_sse_mm_or_ps"),
            (test_x86_sse_mm_or_ps_normal2, "test_x86_sse_mm_or_ps_normal2"),
            (test_x86_sse_mm_or_ps_normal3, "test_x86_sse_mm_or_ps_normal3"),
            (test_x86_sse_mm_or_ps_boundary_min, "test_x86_sse_mm_or_ps_boundary_min"),
            (test_x86_sse_mm_or_ps_boundary_max, "test_x86_sse_mm_or_ps_boundary_max"),
            (
                test_x86_sse_mm_or_ps_boundary_zero,
                "test_x86_sse_mm_or_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_or_ps_boundary_allones,
                "test_x86_sse_mm_or_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_or_ps_boundary_mixed,
                "test_x86_sse_mm_or_ps_boundary_mixed",
            ),
            (test_x86_sse_mm_or_ps_asym_min_max, "test_x86_sse_mm_or_ps_asym_min_max"),
            (test_x86_sse_mm_or_ps_asym_max_min, "test_x86_sse_mm_or_ps_asym_max_min"),
            (
                test_x86_sse_mm_or_ps_prop_commutative,
                "test_x86_sse_mm_or_ps_prop_commutative",
            ),
            (
                test_x86_sse_mm_or_ps_prop_idempotent,
                "test_x86_sse_mm_or_ps_prop_idempotent",
            ),
            (
                test_x86_sse_mm_or_ps_prop_identity,
                "test_x86_sse_mm_or_ps_prop_identity",
            ),
            (test_x86_sse_mm_xor_ps, "test_x86_sse_mm_xor_ps"),
            (test_x86_sse_mm_xor_ps_normal2, "test_x86_sse_mm_xor_ps_normal2"),
            (test_x86_sse_mm_xor_ps_normal3, "test_x86_sse_mm_xor_ps_normal3"),
            (
                test_x86_sse_mm_xor_ps_boundary_min,
                "test_x86_sse_mm_xor_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_xor_ps_boundary_max,
                "test_x86_sse_mm_xor_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_xor_ps_boundary_zero,
                "test_x86_sse_mm_xor_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_xor_ps_boundary_allones,
                "test_x86_sse_mm_xor_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_xor_ps_boundary_mixed,
                "test_x86_sse_mm_xor_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_xor_ps_asym_min_max,
                "test_x86_sse_mm_xor_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_xor_ps_asym_max_min,
                "test_x86_sse_mm_xor_ps_asym_max_min",
            ),
            (
                test_x86_sse_mm_xor_ps_prop_commutative,
                "test_x86_sse_mm_xor_ps_prop_commutative",
            ),
            (
                test_x86_sse_mm_xor_ps_prop_self_zero,
                "test_x86_sse_mm_xor_ps_prop_self_zero",
            ),
            (test_x86_sse_mm_cmpeq_ss, "test_x86_sse_mm_cmpeq_ss"),
            (test_x86_sse_mm_cmpeq_ss_normal2, "test_x86_sse_mm_cmpeq_ss_normal2"),
            (test_x86_sse_mm_cmpeq_ss_normal3, "test_x86_sse_mm_cmpeq_ss_normal3"),
            (
                test_x86_sse_mm_cmpeq_ss_boundary_min,
                "test_x86_sse_mm_cmpeq_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpeq_ss_boundary_max,
                "test_x86_sse_mm_cmpeq_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpeq_ss_boundary_zero,
                "test_x86_sse_mm_cmpeq_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpeq_ss_boundary_allones,
                "test_x86_sse_mm_cmpeq_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpeq_ss_boundary_mixed,
                "test_x86_sse_mm_cmpeq_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpeq_ss_asym_min_max,
                "test_x86_sse_mm_cmpeq_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpeq_ss_asym_max_min,
                "test_x86_sse_mm_cmpeq_ss_asym_max_min",
            ),
            (test_x86_sse_mm_cmplt_ss, "test_x86_sse_mm_cmplt_ss"),
            (test_x86_sse_mm_cmplt_ss_normal2, "test_x86_sse_mm_cmplt_ss_normal2"),
            (test_x86_sse_mm_cmplt_ss_normal3, "test_x86_sse_mm_cmplt_ss_normal3"),
            (
                test_x86_sse_mm_cmplt_ss_boundary_min,
                "test_x86_sse_mm_cmplt_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_cmplt_ss_boundary_max,
                "test_x86_sse_mm_cmplt_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_cmplt_ss_boundary_zero,
                "test_x86_sse_mm_cmplt_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmplt_ss_boundary_allones,
                "test_x86_sse_mm_cmplt_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmplt_ss_boundary_mixed,
                "test_x86_sse_mm_cmplt_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmplt_ss_asym_min_max,
                "test_x86_sse_mm_cmplt_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmplt_ss_asym_max_min,
                "test_x86_sse_mm_cmplt_ss_asym_max_min",
            ),
            (test_x86_sse_mm_cmple_ss, "test_x86_sse_mm_cmple_ss"),
            (test_x86_sse_mm_cmple_ss_normal2, "test_x86_sse_mm_cmple_ss_normal2"),
            (test_x86_sse_mm_cmple_ss_normal3, "test_x86_sse_mm_cmple_ss_normal3"),
            (
                test_x86_sse_mm_cmple_ss_boundary_min,
                "test_x86_sse_mm_cmple_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_cmple_ss_boundary_max,
                "test_x86_sse_mm_cmple_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_cmple_ss_boundary_zero,
                "test_x86_sse_mm_cmple_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmple_ss_boundary_allones,
                "test_x86_sse_mm_cmple_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmple_ss_boundary_mixed,
                "test_x86_sse_mm_cmple_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmple_ss_asym_min_max,
                "test_x86_sse_mm_cmple_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmple_ss_asym_max_min,
                "test_x86_sse_mm_cmple_ss_asym_max_min",
            ),
            (test_x86_sse_mm_cmpgt_ss, "test_x86_sse_mm_cmpgt_ss"),
            (test_x86_sse_mm_cmpgt_ss_normal2, "test_x86_sse_mm_cmpgt_ss_normal2"),
            (test_x86_sse_mm_cmpgt_ss_normal3, "test_x86_sse_mm_cmpgt_ss_normal3"),
            (
                test_x86_sse_mm_cmpgt_ss_boundary_min,
                "test_x86_sse_mm_cmpgt_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpgt_ss_boundary_max,
                "test_x86_sse_mm_cmpgt_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpgt_ss_boundary_zero,
                "test_x86_sse_mm_cmpgt_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpgt_ss_boundary_allones,
                "test_x86_sse_mm_cmpgt_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpgt_ss_boundary_mixed,
                "test_x86_sse_mm_cmpgt_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpgt_ss_asym_min_max,
                "test_x86_sse_mm_cmpgt_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpgt_ss_asym_max_min,
                "test_x86_sse_mm_cmpgt_ss_asym_max_min",
            ),
            (test_x86_sse_mm_cmpge_ss, "test_x86_sse_mm_cmpge_ss"),
            (test_x86_sse_mm_cmpge_ss_normal2, "test_x86_sse_mm_cmpge_ss_normal2"),
            (test_x86_sse_mm_cmpge_ss_normal3, "test_x86_sse_mm_cmpge_ss_normal3"),
            (
                test_x86_sse_mm_cmpge_ss_boundary_min,
                "test_x86_sse_mm_cmpge_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpge_ss_boundary_max,
                "test_x86_sse_mm_cmpge_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpge_ss_boundary_zero,
                "test_x86_sse_mm_cmpge_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpge_ss_boundary_allones,
                "test_x86_sse_mm_cmpge_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpge_ss_boundary_mixed,
                "test_x86_sse_mm_cmpge_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpge_ss_asym_min_max,
                "test_x86_sse_mm_cmpge_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpge_ss_asym_max_min,
                "test_x86_sse_mm_cmpge_ss_asym_max_min",
            ),
            (test_x86_sse_mm_cmpneq_ss, "test_x86_sse_mm_cmpneq_ss"),
            (test_x86_sse_mm_cmpneq_ss_normal2, "test_x86_sse_mm_cmpneq_ss_normal2"),
            (test_x86_sse_mm_cmpneq_ss_normal3, "test_x86_sse_mm_cmpneq_ss_normal3"),
            (
                test_x86_sse_mm_cmpneq_ss_boundary_min,
                "test_x86_sse_mm_cmpneq_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpneq_ss_boundary_max,
                "test_x86_sse_mm_cmpneq_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpneq_ss_boundary_zero,
                "test_x86_sse_mm_cmpneq_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpneq_ss_boundary_allones,
                "test_x86_sse_mm_cmpneq_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpneq_ss_boundary_mixed,
                "test_x86_sse_mm_cmpneq_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpneq_ss_asym_min_max,
                "test_x86_sse_mm_cmpneq_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpneq_ss_asym_max_min,
                "test_x86_sse_mm_cmpneq_ss_asym_max_min",
            ),
            (test_x86_sse_mm_cmpnlt_ss, "test_x86_sse_mm_cmpnlt_ss"),
            (test_x86_sse_mm_cmpnlt_ss_normal2, "test_x86_sse_mm_cmpnlt_ss_normal2"),
            (test_x86_sse_mm_cmpnlt_ss_normal3, "test_x86_sse_mm_cmpnlt_ss_normal3"),
            (
                test_x86_sse_mm_cmpnlt_ss_boundary_min,
                "test_x86_sse_mm_cmpnlt_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpnlt_ss_boundary_max,
                "test_x86_sse_mm_cmpnlt_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpnlt_ss_boundary_zero,
                "test_x86_sse_mm_cmpnlt_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpnlt_ss_boundary_allones,
                "test_x86_sse_mm_cmpnlt_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpnlt_ss_boundary_mixed,
                "test_x86_sse_mm_cmpnlt_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpnlt_ss_asym_min_max,
                "test_x86_sse_mm_cmpnlt_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpnlt_ss_asym_max_min,
                "test_x86_sse_mm_cmpnlt_ss_asym_max_min",
            ),
            (test_x86_sse_mm_cmpnle_ss, "test_x86_sse_mm_cmpnle_ss"),
            (test_x86_sse_mm_cmpnle_ss_normal2, "test_x86_sse_mm_cmpnle_ss_normal2"),
            (test_x86_sse_mm_cmpnle_ss_normal3, "test_x86_sse_mm_cmpnle_ss_normal3"),
            (
                test_x86_sse_mm_cmpnle_ss_boundary_min,
                "test_x86_sse_mm_cmpnle_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpnle_ss_boundary_max,
                "test_x86_sse_mm_cmpnle_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpnle_ss_boundary_zero,
                "test_x86_sse_mm_cmpnle_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpnle_ss_boundary_allones,
                "test_x86_sse_mm_cmpnle_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpnle_ss_boundary_mixed,
                "test_x86_sse_mm_cmpnle_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpnle_ss_asym_min_max,
                "test_x86_sse_mm_cmpnle_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpnle_ss_asym_max_min,
                "test_x86_sse_mm_cmpnle_ss_asym_max_min",
            ),
            (test_x86_sse_mm_cmpngt_ss, "test_x86_sse_mm_cmpngt_ss"),
            (test_x86_sse_mm_cmpngt_ss_normal2, "test_x86_sse_mm_cmpngt_ss_normal2"),
            (test_x86_sse_mm_cmpngt_ss_normal3, "test_x86_sse_mm_cmpngt_ss_normal3"),
            (
                test_x86_sse_mm_cmpngt_ss_boundary_min,
                "test_x86_sse_mm_cmpngt_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpngt_ss_boundary_max,
                "test_x86_sse_mm_cmpngt_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpngt_ss_boundary_zero,
                "test_x86_sse_mm_cmpngt_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpngt_ss_boundary_allones,
                "test_x86_sse_mm_cmpngt_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpngt_ss_boundary_mixed,
                "test_x86_sse_mm_cmpngt_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpngt_ss_asym_min_max,
                "test_x86_sse_mm_cmpngt_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpngt_ss_asym_max_min,
                "test_x86_sse_mm_cmpngt_ss_asym_max_min",
            ),
            (test_x86_sse_mm_cmpnge_ss, "test_x86_sse_mm_cmpnge_ss"),
            (test_x86_sse_mm_cmpnge_ss_normal2, "test_x86_sse_mm_cmpnge_ss_normal2"),
            (test_x86_sse_mm_cmpnge_ss_normal3, "test_x86_sse_mm_cmpnge_ss_normal3"),
            (
                test_x86_sse_mm_cmpnge_ss_boundary_min,
                "test_x86_sse_mm_cmpnge_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpnge_ss_boundary_max,
                "test_x86_sse_mm_cmpnge_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpnge_ss_boundary_zero,
                "test_x86_sse_mm_cmpnge_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpnge_ss_boundary_allones,
                "test_x86_sse_mm_cmpnge_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpnge_ss_boundary_mixed,
                "test_x86_sse_mm_cmpnge_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpnge_ss_asym_min_max,
                "test_x86_sse_mm_cmpnge_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpnge_ss_asym_max_min,
                "test_x86_sse_mm_cmpnge_ss_asym_max_min",
            ),
            (test_x86_sse_mm_cmpord_ss, "test_x86_sse_mm_cmpord_ss"),
            (test_x86_sse_mm_cmpord_ss_normal2, "test_x86_sse_mm_cmpord_ss_normal2"),
            (test_x86_sse_mm_cmpord_ss_normal3, "test_x86_sse_mm_cmpord_ss_normal3"),
            (
                test_x86_sse_mm_cmpord_ss_boundary_min,
                "test_x86_sse_mm_cmpord_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpord_ss_boundary_max,
                "test_x86_sse_mm_cmpord_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpord_ss_boundary_zero,
                "test_x86_sse_mm_cmpord_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpord_ss_boundary_allones,
                "test_x86_sse_mm_cmpord_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpord_ss_boundary_mixed,
                "test_x86_sse_mm_cmpord_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpord_ss_asym_min_max,
                "test_x86_sse_mm_cmpord_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpord_ss_asym_max_min,
                "test_x86_sse_mm_cmpord_ss_asym_max_min",
            ),
            (test_x86_sse_mm_cmpunord_ss, "test_x86_sse_mm_cmpunord_ss"),
            (
                test_x86_sse_mm_cmpunord_ss_normal2,
                "test_x86_sse_mm_cmpunord_ss_normal2",
            ),
            (
                test_x86_sse_mm_cmpunord_ss_normal3,
                "test_x86_sse_mm_cmpunord_ss_normal3",
            ),
            (
                test_x86_sse_mm_cmpunord_ss_boundary_min,
                "test_x86_sse_mm_cmpunord_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpunord_ss_boundary_max,
                "test_x86_sse_mm_cmpunord_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpunord_ss_boundary_zero,
                "test_x86_sse_mm_cmpunord_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpunord_ss_boundary_allones,
                "test_x86_sse_mm_cmpunord_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpunord_ss_boundary_mixed,
                "test_x86_sse_mm_cmpunord_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpunord_ss_asym_min_max,
                "test_x86_sse_mm_cmpunord_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpunord_ss_asym_max_min,
                "test_x86_sse_mm_cmpunord_ss_asym_max_min",
            ),
            (test_x86_sse_mm_cmpeq_ps, "test_x86_sse_mm_cmpeq_ps"),
            (test_x86_sse_mm_cmpeq_ps_normal2, "test_x86_sse_mm_cmpeq_ps_normal2"),
            (test_x86_sse_mm_cmpeq_ps_normal3, "test_x86_sse_mm_cmpeq_ps_normal3"),
            (
                test_x86_sse_mm_cmpeq_ps_boundary_min,
                "test_x86_sse_mm_cmpeq_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpeq_ps_boundary_max,
                "test_x86_sse_mm_cmpeq_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpeq_ps_boundary_zero,
                "test_x86_sse_mm_cmpeq_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpeq_ps_boundary_allones,
                "test_x86_sse_mm_cmpeq_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpeq_ps_boundary_mixed,
                "test_x86_sse_mm_cmpeq_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpeq_ps_asym_min_max,
                "test_x86_sse_mm_cmpeq_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpeq_ps_asym_max_min,
                "test_x86_sse_mm_cmpeq_ps_asym_max_min",
            ),
            (test_x86_sse_mm_cmplt_ps, "test_x86_sse_mm_cmplt_ps"),
            (test_x86_sse_mm_cmplt_ps_normal2, "test_x86_sse_mm_cmplt_ps_normal2"),
            (test_x86_sse_mm_cmplt_ps_normal3, "test_x86_sse_mm_cmplt_ps_normal3"),
            (
                test_x86_sse_mm_cmplt_ps_boundary_min,
                "test_x86_sse_mm_cmplt_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_cmplt_ps_boundary_max,
                "test_x86_sse_mm_cmplt_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_cmplt_ps_boundary_zero,
                "test_x86_sse_mm_cmplt_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmplt_ps_boundary_allones,
                "test_x86_sse_mm_cmplt_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmplt_ps_boundary_mixed,
                "test_x86_sse_mm_cmplt_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmplt_ps_asym_min_max,
                "test_x86_sse_mm_cmplt_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmplt_ps_asym_max_min,
                "test_x86_sse_mm_cmplt_ps_asym_max_min",
            ),
            (test_x86_sse_mm_cmple_ps, "test_x86_sse_mm_cmple_ps"),
            (test_x86_sse_mm_cmple_ps_normal2, "test_x86_sse_mm_cmple_ps_normal2"),
            (test_x86_sse_mm_cmple_ps_normal3, "test_x86_sse_mm_cmple_ps_normal3"),
            (
                test_x86_sse_mm_cmple_ps_boundary_min,
                "test_x86_sse_mm_cmple_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_cmple_ps_boundary_max,
                "test_x86_sse_mm_cmple_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_cmple_ps_boundary_zero,
                "test_x86_sse_mm_cmple_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmple_ps_boundary_allones,
                "test_x86_sse_mm_cmple_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmple_ps_boundary_mixed,
                "test_x86_sse_mm_cmple_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmple_ps_asym_min_max,
                "test_x86_sse_mm_cmple_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmple_ps_asym_max_min,
                "test_x86_sse_mm_cmple_ps_asym_max_min",
            ),
            (test_x86_sse_mm_cmpgt_ps, "test_x86_sse_mm_cmpgt_ps"),
            (test_x86_sse_mm_cmpgt_ps_normal2, "test_x86_sse_mm_cmpgt_ps_normal2"),
            (test_x86_sse_mm_cmpgt_ps_normal3, "test_x86_sse_mm_cmpgt_ps_normal3"),
            (
                test_x86_sse_mm_cmpgt_ps_boundary_min,
                "test_x86_sse_mm_cmpgt_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpgt_ps_boundary_max,
                "test_x86_sse_mm_cmpgt_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpgt_ps_boundary_zero,
                "test_x86_sse_mm_cmpgt_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpgt_ps_boundary_allones,
                "test_x86_sse_mm_cmpgt_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpgt_ps_boundary_mixed,
                "test_x86_sse_mm_cmpgt_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpgt_ps_asym_min_max,
                "test_x86_sse_mm_cmpgt_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpgt_ps_asym_max_min,
                "test_x86_sse_mm_cmpgt_ps_asym_max_min",
            ),
            (test_x86_sse_mm_cmpge_ps, "test_x86_sse_mm_cmpge_ps"),
            (test_x86_sse_mm_cmpge_ps_normal2, "test_x86_sse_mm_cmpge_ps_normal2"),
            (test_x86_sse_mm_cmpge_ps_normal3, "test_x86_sse_mm_cmpge_ps_normal3"),
            (
                test_x86_sse_mm_cmpge_ps_boundary_min,
                "test_x86_sse_mm_cmpge_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpge_ps_boundary_max,
                "test_x86_sse_mm_cmpge_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpge_ps_boundary_zero,
                "test_x86_sse_mm_cmpge_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpge_ps_boundary_allones,
                "test_x86_sse_mm_cmpge_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpge_ps_boundary_mixed,
                "test_x86_sse_mm_cmpge_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpge_ps_asym_min_max,
                "test_x86_sse_mm_cmpge_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpge_ps_asym_max_min,
                "test_x86_sse_mm_cmpge_ps_asym_max_min",
            ),
            (test_x86_sse_mm_cmpneq_ps, "test_x86_sse_mm_cmpneq_ps"),
            (test_x86_sse_mm_cmpneq_ps_normal2, "test_x86_sse_mm_cmpneq_ps_normal2"),
            (test_x86_sse_mm_cmpneq_ps_normal3, "test_x86_sse_mm_cmpneq_ps_normal3"),
            (
                test_x86_sse_mm_cmpneq_ps_boundary_min,
                "test_x86_sse_mm_cmpneq_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpneq_ps_boundary_max,
                "test_x86_sse_mm_cmpneq_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpneq_ps_boundary_zero,
                "test_x86_sse_mm_cmpneq_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpneq_ps_boundary_allones,
                "test_x86_sse_mm_cmpneq_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpneq_ps_boundary_mixed,
                "test_x86_sse_mm_cmpneq_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpneq_ps_asym_min_max,
                "test_x86_sse_mm_cmpneq_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpneq_ps_asym_max_min,
                "test_x86_sse_mm_cmpneq_ps_asym_max_min",
            ),
            (test_x86_sse_mm_cmpnlt_ps, "test_x86_sse_mm_cmpnlt_ps"),
            (test_x86_sse_mm_cmpnlt_ps_normal2, "test_x86_sse_mm_cmpnlt_ps_normal2"),
            (test_x86_sse_mm_cmpnlt_ps_normal3, "test_x86_sse_mm_cmpnlt_ps_normal3"),
            (
                test_x86_sse_mm_cmpnlt_ps_boundary_min,
                "test_x86_sse_mm_cmpnlt_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpnlt_ps_boundary_max,
                "test_x86_sse_mm_cmpnlt_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpnlt_ps_boundary_zero,
                "test_x86_sse_mm_cmpnlt_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpnlt_ps_boundary_allones,
                "test_x86_sse_mm_cmpnlt_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpnlt_ps_boundary_mixed,
                "test_x86_sse_mm_cmpnlt_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpnlt_ps_asym_min_max,
                "test_x86_sse_mm_cmpnlt_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpnlt_ps_asym_max_min,
                "test_x86_sse_mm_cmpnlt_ps_asym_max_min",
            ),
            (test_x86_sse_mm_cmpnle_ps, "test_x86_sse_mm_cmpnle_ps"),
            (test_x86_sse_mm_cmpnle_ps_normal2, "test_x86_sse_mm_cmpnle_ps_normal2"),
            (test_x86_sse_mm_cmpnle_ps_normal3, "test_x86_sse_mm_cmpnle_ps_normal3"),
            (
                test_x86_sse_mm_cmpnle_ps_boundary_min,
                "test_x86_sse_mm_cmpnle_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpnle_ps_boundary_max,
                "test_x86_sse_mm_cmpnle_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpnle_ps_boundary_zero,
                "test_x86_sse_mm_cmpnle_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpnle_ps_boundary_allones,
                "test_x86_sse_mm_cmpnle_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpnle_ps_boundary_mixed,
                "test_x86_sse_mm_cmpnle_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpnle_ps_asym_min_max,
                "test_x86_sse_mm_cmpnle_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpnle_ps_asym_max_min,
                "test_x86_sse_mm_cmpnle_ps_asym_max_min",
            ),
            (test_x86_sse_mm_cmpngt_ps, "test_x86_sse_mm_cmpngt_ps"),
            (test_x86_sse_mm_cmpngt_ps_normal2, "test_x86_sse_mm_cmpngt_ps_normal2"),
            (test_x86_sse_mm_cmpngt_ps_normal3, "test_x86_sse_mm_cmpngt_ps_normal3"),
            (
                test_x86_sse_mm_cmpngt_ps_boundary_min,
                "test_x86_sse_mm_cmpngt_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpngt_ps_boundary_max,
                "test_x86_sse_mm_cmpngt_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpngt_ps_boundary_zero,
                "test_x86_sse_mm_cmpngt_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpngt_ps_boundary_allones,
                "test_x86_sse_mm_cmpngt_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpngt_ps_boundary_mixed,
                "test_x86_sse_mm_cmpngt_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpngt_ps_asym_min_max,
                "test_x86_sse_mm_cmpngt_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpngt_ps_asym_max_min,
                "test_x86_sse_mm_cmpngt_ps_asym_max_min",
            ),
            (test_x86_sse_mm_cmpnge_ps, "test_x86_sse_mm_cmpnge_ps"),
            (test_x86_sse_mm_cmpnge_ps_normal2, "test_x86_sse_mm_cmpnge_ps_normal2"),
            (test_x86_sse_mm_cmpnge_ps_normal3, "test_x86_sse_mm_cmpnge_ps_normal3"),
            (
                test_x86_sse_mm_cmpnge_ps_boundary_min,
                "test_x86_sse_mm_cmpnge_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpnge_ps_boundary_max,
                "test_x86_sse_mm_cmpnge_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpnge_ps_boundary_zero,
                "test_x86_sse_mm_cmpnge_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpnge_ps_boundary_allones,
                "test_x86_sse_mm_cmpnge_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpnge_ps_boundary_mixed,
                "test_x86_sse_mm_cmpnge_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpnge_ps_asym_min_max,
                "test_x86_sse_mm_cmpnge_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpnge_ps_asym_max_min,
                "test_x86_sse_mm_cmpnge_ps_asym_max_min",
            ),
            (test_x86_sse_mm_cmpord_ps, "test_x86_sse_mm_cmpord_ps"),
            (test_x86_sse_mm_cmpord_ps_normal2, "test_x86_sse_mm_cmpord_ps_normal2"),
            (test_x86_sse_mm_cmpord_ps_normal3, "test_x86_sse_mm_cmpord_ps_normal3"),
            (
                test_x86_sse_mm_cmpord_ps_boundary_min,
                "test_x86_sse_mm_cmpord_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpord_ps_boundary_max,
                "test_x86_sse_mm_cmpord_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpord_ps_boundary_zero,
                "test_x86_sse_mm_cmpord_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpord_ps_boundary_allones,
                "test_x86_sse_mm_cmpord_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpord_ps_boundary_mixed,
                "test_x86_sse_mm_cmpord_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpord_ps_asym_min_max,
                "test_x86_sse_mm_cmpord_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpord_ps_asym_max_min,
                "test_x86_sse_mm_cmpord_ps_asym_max_min",
            ),
            (test_x86_sse_mm_cmpunord_ps, "test_x86_sse_mm_cmpunord_ps"),
            (
                test_x86_sse_mm_cmpunord_ps_normal2,
                "test_x86_sse_mm_cmpunord_ps_normal2",
            ),
            (
                test_x86_sse_mm_cmpunord_ps_normal3,
                "test_x86_sse_mm_cmpunord_ps_normal3",
            ),
            (
                test_x86_sse_mm_cmpunord_ps_boundary_min,
                "test_x86_sse_mm_cmpunord_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_cmpunord_ps_boundary_max,
                "test_x86_sse_mm_cmpunord_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_cmpunord_ps_boundary_zero,
                "test_x86_sse_mm_cmpunord_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_cmpunord_ps_boundary_allones,
                "test_x86_sse_mm_cmpunord_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_cmpunord_ps_boundary_mixed,
                "test_x86_sse_mm_cmpunord_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_cmpunord_ps_asym_min_max,
                "test_x86_sse_mm_cmpunord_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_cmpunord_ps_asym_max_min,
                "test_x86_sse_mm_cmpunord_ps_asym_max_min",
            ),
            (test_x86_sse_mm_comieq_ss, "test_x86_sse_mm_comieq_ss"),
            (test_x86_sse_mm_comieq_ss_normal2, "test_x86_sse_mm_comieq_ss_normal2"),
            (test_x86_sse_mm_comieq_ss_normal3, "test_x86_sse_mm_comieq_ss_normal3"),
            (
                test_x86_sse_mm_comieq_ss_boundary_min,
                "test_x86_sse_mm_comieq_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_comieq_ss_boundary_max,
                "test_x86_sse_mm_comieq_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_comieq_ss_boundary_zero,
                "test_x86_sse_mm_comieq_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_comieq_ss_boundary_allones,
                "test_x86_sse_mm_comieq_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_comieq_ss_boundary_mixed,
                "test_x86_sse_mm_comieq_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_comieq_ss_asym_min_max,
                "test_x86_sse_mm_comieq_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_comieq_ss_asym_max_min,
                "test_x86_sse_mm_comieq_ss_asym_max_min",
            ),
            (test_x86_sse_mm_comilt_ss, "test_x86_sse_mm_comilt_ss"),
            (test_x86_sse_mm_comilt_ss_normal2, "test_x86_sse_mm_comilt_ss_normal2"),
            (test_x86_sse_mm_comilt_ss_normal3, "test_x86_sse_mm_comilt_ss_normal3"),
            (
                test_x86_sse_mm_comilt_ss_boundary_min,
                "test_x86_sse_mm_comilt_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_comilt_ss_boundary_max,
                "test_x86_sse_mm_comilt_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_comilt_ss_boundary_zero,
                "test_x86_sse_mm_comilt_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_comilt_ss_boundary_allones,
                "test_x86_sse_mm_comilt_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_comilt_ss_boundary_mixed,
                "test_x86_sse_mm_comilt_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_comilt_ss_asym_min_max,
                "test_x86_sse_mm_comilt_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_comilt_ss_asym_max_min,
                "test_x86_sse_mm_comilt_ss_asym_max_min",
            ),
            (test_x86_sse_mm_comile_ss, "test_x86_sse_mm_comile_ss"),
            (test_x86_sse_mm_comile_ss_normal2, "test_x86_sse_mm_comile_ss_normal2"),
            (test_x86_sse_mm_comile_ss_normal3, "test_x86_sse_mm_comile_ss_normal3"),
            (
                test_x86_sse_mm_comile_ss_boundary_min,
                "test_x86_sse_mm_comile_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_comile_ss_boundary_max,
                "test_x86_sse_mm_comile_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_comile_ss_boundary_zero,
                "test_x86_sse_mm_comile_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_comile_ss_boundary_allones,
                "test_x86_sse_mm_comile_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_comile_ss_boundary_mixed,
                "test_x86_sse_mm_comile_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_comile_ss_asym_min_max,
                "test_x86_sse_mm_comile_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_comile_ss_asym_max_min,
                "test_x86_sse_mm_comile_ss_asym_max_min",
            ),
            (test_x86_sse_mm_comigt_ss, "test_x86_sse_mm_comigt_ss"),
            (test_x86_sse_mm_comigt_ss_normal2, "test_x86_sse_mm_comigt_ss_normal2"),
            (test_x86_sse_mm_comigt_ss_normal3, "test_x86_sse_mm_comigt_ss_normal3"),
            (
                test_x86_sse_mm_comigt_ss_boundary_min,
                "test_x86_sse_mm_comigt_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_comigt_ss_boundary_max,
                "test_x86_sse_mm_comigt_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_comigt_ss_boundary_zero,
                "test_x86_sse_mm_comigt_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_comigt_ss_boundary_allones,
                "test_x86_sse_mm_comigt_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_comigt_ss_boundary_mixed,
                "test_x86_sse_mm_comigt_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_comigt_ss_asym_min_max,
                "test_x86_sse_mm_comigt_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_comigt_ss_asym_max_min,
                "test_x86_sse_mm_comigt_ss_asym_max_min",
            ),
            (test_x86_sse_mm_comige_ss, "test_x86_sse_mm_comige_ss"),
            (test_x86_sse_mm_comige_ss_normal2, "test_x86_sse_mm_comige_ss_normal2"),
            (test_x86_sse_mm_comige_ss_normal3, "test_x86_sse_mm_comige_ss_normal3"),
            (
                test_x86_sse_mm_comige_ss_boundary_min,
                "test_x86_sse_mm_comige_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_comige_ss_boundary_max,
                "test_x86_sse_mm_comige_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_comige_ss_boundary_zero,
                "test_x86_sse_mm_comige_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_comige_ss_boundary_allones,
                "test_x86_sse_mm_comige_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_comige_ss_boundary_mixed,
                "test_x86_sse_mm_comige_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_comige_ss_asym_min_max,
                "test_x86_sse_mm_comige_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_comige_ss_asym_max_min,
                "test_x86_sse_mm_comige_ss_asym_max_min",
            ),
            (test_x86_sse_mm_comineq_ss, "test_x86_sse_mm_comineq_ss"),
            (test_x86_sse_mm_comineq_ss_normal2, "test_x86_sse_mm_comineq_ss_normal2"),
            (test_x86_sse_mm_comineq_ss_normal3, "test_x86_sse_mm_comineq_ss_normal3"),
            (
                test_x86_sse_mm_comineq_ss_boundary_min,
                "test_x86_sse_mm_comineq_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_comineq_ss_boundary_max,
                "test_x86_sse_mm_comineq_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_comineq_ss_boundary_zero,
                "test_x86_sse_mm_comineq_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_comineq_ss_boundary_allones,
                "test_x86_sse_mm_comineq_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_comineq_ss_boundary_mixed,
                "test_x86_sse_mm_comineq_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_comineq_ss_asym_min_max,
                "test_x86_sse_mm_comineq_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_comineq_ss_asym_max_min,
                "test_x86_sse_mm_comineq_ss_asym_max_min",
            ),
            (test_x86_sse_mm_ucomieq_ss, "test_x86_sse_mm_ucomieq_ss"),
            (test_x86_sse_mm_ucomieq_ss_normal2, "test_x86_sse_mm_ucomieq_ss_normal2"),
            (test_x86_sse_mm_ucomieq_ss_normal3, "test_x86_sse_mm_ucomieq_ss_normal3"),
            (
                test_x86_sse_mm_ucomieq_ss_boundary_min,
                "test_x86_sse_mm_ucomieq_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_ucomieq_ss_boundary_max,
                "test_x86_sse_mm_ucomieq_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_ucomieq_ss_boundary_zero,
                "test_x86_sse_mm_ucomieq_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_ucomieq_ss_boundary_allones,
                "test_x86_sse_mm_ucomieq_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_ucomieq_ss_boundary_mixed,
                "test_x86_sse_mm_ucomieq_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_ucomieq_ss_asym_min_max,
                "test_x86_sse_mm_ucomieq_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_ucomieq_ss_asym_max_min,
                "test_x86_sse_mm_ucomieq_ss_asym_max_min",
            ),
            (test_x86_sse_mm_ucomilt_ss, "test_x86_sse_mm_ucomilt_ss"),
            (test_x86_sse_mm_ucomilt_ss_normal2, "test_x86_sse_mm_ucomilt_ss_normal2"),
            (test_x86_sse_mm_ucomilt_ss_normal3, "test_x86_sse_mm_ucomilt_ss_normal3"),
            (
                test_x86_sse_mm_ucomilt_ss_boundary_min,
                "test_x86_sse_mm_ucomilt_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_ucomilt_ss_boundary_max,
                "test_x86_sse_mm_ucomilt_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_ucomilt_ss_boundary_zero,
                "test_x86_sse_mm_ucomilt_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_ucomilt_ss_boundary_allones,
                "test_x86_sse_mm_ucomilt_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_ucomilt_ss_boundary_mixed,
                "test_x86_sse_mm_ucomilt_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_ucomilt_ss_asym_min_max,
                "test_x86_sse_mm_ucomilt_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_ucomilt_ss_asym_max_min,
                "test_x86_sse_mm_ucomilt_ss_asym_max_min",
            ),
            (test_x86_sse_mm_ucomile_ss, "test_x86_sse_mm_ucomile_ss"),
            (test_x86_sse_mm_ucomile_ss_normal2, "test_x86_sse_mm_ucomile_ss_normal2"),
            (test_x86_sse_mm_ucomile_ss_normal3, "test_x86_sse_mm_ucomile_ss_normal3"),
            (
                test_x86_sse_mm_ucomile_ss_boundary_min,
                "test_x86_sse_mm_ucomile_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_ucomile_ss_boundary_max,
                "test_x86_sse_mm_ucomile_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_ucomile_ss_boundary_zero,
                "test_x86_sse_mm_ucomile_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_ucomile_ss_boundary_allones,
                "test_x86_sse_mm_ucomile_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_ucomile_ss_boundary_mixed,
                "test_x86_sse_mm_ucomile_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_ucomile_ss_asym_min_max,
                "test_x86_sse_mm_ucomile_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_ucomile_ss_asym_max_min,
                "test_x86_sse_mm_ucomile_ss_asym_max_min",
            ),
            (test_x86_sse_mm_ucomigt_ss, "test_x86_sse_mm_ucomigt_ss"),
            (test_x86_sse_mm_ucomigt_ss_normal2, "test_x86_sse_mm_ucomigt_ss_normal2"),
            (test_x86_sse_mm_ucomigt_ss_normal3, "test_x86_sse_mm_ucomigt_ss_normal3"),
            (
                test_x86_sse_mm_ucomigt_ss_boundary_min,
                "test_x86_sse_mm_ucomigt_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_ucomigt_ss_boundary_max,
                "test_x86_sse_mm_ucomigt_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_ucomigt_ss_boundary_zero,
                "test_x86_sse_mm_ucomigt_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_ucomigt_ss_boundary_allones,
                "test_x86_sse_mm_ucomigt_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_ucomigt_ss_boundary_mixed,
                "test_x86_sse_mm_ucomigt_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_ucomigt_ss_asym_min_max,
                "test_x86_sse_mm_ucomigt_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_ucomigt_ss_asym_max_min,
                "test_x86_sse_mm_ucomigt_ss_asym_max_min",
            ),
            (test_x86_sse_mm_ucomige_ss, "test_x86_sse_mm_ucomige_ss"),
            (test_x86_sse_mm_ucomige_ss_normal2, "test_x86_sse_mm_ucomige_ss_normal2"),
            (test_x86_sse_mm_ucomige_ss_normal3, "test_x86_sse_mm_ucomige_ss_normal3"),
            (
                test_x86_sse_mm_ucomige_ss_boundary_min,
                "test_x86_sse_mm_ucomige_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_ucomige_ss_boundary_max,
                "test_x86_sse_mm_ucomige_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_ucomige_ss_boundary_zero,
                "test_x86_sse_mm_ucomige_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_ucomige_ss_boundary_allones,
                "test_x86_sse_mm_ucomige_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_ucomige_ss_boundary_mixed,
                "test_x86_sse_mm_ucomige_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_ucomige_ss_asym_min_max,
                "test_x86_sse_mm_ucomige_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_ucomige_ss_asym_max_min,
                "test_x86_sse_mm_ucomige_ss_asym_max_min",
            ),
            (test_x86_sse_mm_ucomineq_ss, "test_x86_sse_mm_ucomineq_ss"),
            (
                test_x86_sse_mm_ucomineq_ss_normal2,
                "test_x86_sse_mm_ucomineq_ss_normal2",
            ),
            (
                test_x86_sse_mm_ucomineq_ss_normal3,
                "test_x86_sse_mm_ucomineq_ss_normal3",
            ),
            (
                test_x86_sse_mm_ucomineq_ss_boundary_min,
                "test_x86_sse_mm_ucomineq_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_ucomineq_ss_boundary_max,
                "test_x86_sse_mm_ucomineq_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_ucomineq_ss_boundary_zero,
                "test_x86_sse_mm_ucomineq_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_ucomineq_ss_boundary_allones,
                "test_x86_sse_mm_ucomineq_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_ucomineq_ss_boundary_mixed,
                "test_x86_sse_mm_ucomineq_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_ucomineq_ss_asym_min_max,
                "test_x86_sse_mm_ucomineq_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_ucomineq_ss_asym_max_min,
                "test_x86_sse_mm_ucomineq_ss_asym_max_min",
            ),
            (test_x86_sse_mm_cvtss_si32, "test_x86_sse_mm_cvtss_si32"),
            (test_x86_sse_mm_cvtss_si32_normal2, "test_x86_sse_mm_cvtss_si32_normal2"),
            (test_x86_sse_mm_cvtss_si32_normal3, "test_x86_sse_mm_cvtss_si32_normal3"),
            (
                test_x86_sse_mm_cvtss_si32_boundary_min,
                "test_x86_sse_mm_cvtss_si32_boundary_min",
            ),
            (
                test_x86_sse_mm_cvtss_si32_boundary_max,
                "test_x86_sse_mm_cvtss_si32_boundary_max",
            ),
            (
                test_x86_sse_mm_cvtss_si32_boundary_zero,
                "test_x86_sse_mm_cvtss_si32_boundary_zero",
            ),
            (
                test_x86_sse_mm_cvtss_si32_boundary_allones,
                "test_x86_sse_mm_cvtss_si32_boundary_allones",
            ),
            (
                test_x86_sse_mm_cvtss_si32_boundary_mixed,
                "test_x86_sse_mm_cvtss_si32_boundary_mixed",
            ),
            (test_x86_sse_mm_cvt_ss2si, "test_x86_sse_mm_cvt_ss2si"),
            (test_x86_sse_mm_cvt_ss2si_normal2, "test_x86_sse_mm_cvt_ss2si_normal2"),
            (test_x86_sse_mm_cvt_ss2si_normal3, "test_x86_sse_mm_cvt_ss2si_normal3"),
            (
                test_x86_sse_mm_cvt_ss2si_boundary_min,
                "test_x86_sse_mm_cvt_ss2si_boundary_min",
            ),
            (
                test_x86_sse_mm_cvt_ss2si_boundary_max,
                "test_x86_sse_mm_cvt_ss2si_boundary_max",
            ),
            (
                test_x86_sse_mm_cvt_ss2si_boundary_zero,
                "test_x86_sse_mm_cvt_ss2si_boundary_zero",
            ),
            (
                test_x86_sse_mm_cvt_ss2si_boundary_allones,
                "test_x86_sse_mm_cvt_ss2si_boundary_allones",
            ),
            (
                test_x86_sse_mm_cvt_ss2si_boundary_mixed,
                "test_x86_sse_mm_cvt_ss2si_boundary_mixed",
            ),
            (test_x86_sse_mm_cvttss_si32, "test_x86_sse_mm_cvttss_si32"),
            (
                test_x86_sse_mm_cvttss_si32_normal2,
                "test_x86_sse_mm_cvttss_si32_normal2",
            ),
            (
                test_x86_sse_mm_cvttss_si32_normal3,
                "test_x86_sse_mm_cvttss_si32_normal3",
            ),
            (
                test_x86_sse_mm_cvttss_si32_boundary_min,
                "test_x86_sse_mm_cvttss_si32_boundary_min",
            ),
            (
                test_x86_sse_mm_cvttss_si32_boundary_max,
                "test_x86_sse_mm_cvttss_si32_boundary_max",
            ),
            (
                test_x86_sse_mm_cvttss_si32_boundary_zero,
                "test_x86_sse_mm_cvttss_si32_boundary_zero",
            ),
            (
                test_x86_sse_mm_cvttss_si32_boundary_allones,
                "test_x86_sse_mm_cvttss_si32_boundary_allones",
            ),
            (
                test_x86_sse_mm_cvttss_si32_boundary_mixed,
                "test_x86_sse_mm_cvttss_si32_boundary_mixed",
            ),
            (test_x86_sse_mm_cvtt_ss2si, "test_x86_sse_mm_cvtt_ss2si"),
            (test_x86_sse_mm_cvtt_ss2si_normal2, "test_x86_sse_mm_cvtt_ss2si_normal2"),
            (test_x86_sse_mm_cvtt_ss2si_normal3, "test_x86_sse_mm_cvtt_ss2si_normal3"),
            (
                test_x86_sse_mm_cvtt_ss2si_boundary_min,
                "test_x86_sse_mm_cvtt_ss2si_boundary_min",
            ),
            (
                test_x86_sse_mm_cvtt_ss2si_boundary_max,
                "test_x86_sse_mm_cvtt_ss2si_boundary_max",
            ),
            (
                test_x86_sse_mm_cvtt_ss2si_boundary_zero,
                "test_x86_sse_mm_cvtt_ss2si_boundary_zero",
            ),
            (
                test_x86_sse_mm_cvtt_ss2si_boundary_allones,
                "test_x86_sse_mm_cvtt_ss2si_boundary_allones",
            ),
            (
                test_x86_sse_mm_cvtt_ss2si_boundary_mixed,
                "test_x86_sse_mm_cvtt_ss2si_boundary_mixed",
            ),
            (test_x86_sse_mm_cvtss_f32, "test_x86_sse_mm_cvtss_f32"),
            (test_x86_sse_mm_cvtss_f32_normal2, "test_x86_sse_mm_cvtss_f32_normal2"),
            (test_x86_sse_mm_cvtss_f32_normal3, "test_x86_sse_mm_cvtss_f32_normal3"),
            (
                test_x86_sse_mm_cvtss_f32_boundary_min,
                "test_x86_sse_mm_cvtss_f32_boundary_min",
            ),
            (
                test_x86_sse_mm_cvtss_f32_boundary_max,
                "test_x86_sse_mm_cvtss_f32_boundary_max",
            ),
            (
                test_x86_sse_mm_cvtss_f32_boundary_zero,
                "test_x86_sse_mm_cvtss_f32_boundary_zero",
            ),
            (
                test_x86_sse_mm_cvtss_f32_boundary_allones,
                "test_x86_sse_mm_cvtss_f32_boundary_allones",
            ),
            (
                test_x86_sse_mm_cvtss_f32_boundary_mixed,
                "test_x86_sse_mm_cvtss_f32_boundary_mixed",
            ),
            (test_x86_sse_mm_cvtsi32_ss, "test_x86_sse_mm_cvtsi32_ss"),
            (test_x86_sse_mm_cvtsi32_ss_normal2, "test_x86_sse_mm_cvtsi32_ss_normal2"),
            (test_x86_sse_mm_cvtsi32_ss_normal3, "test_x86_sse_mm_cvtsi32_ss_normal3"),
            (
                test_x86_sse_mm_cvtsi32_ss_boundary_min,
                "test_x86_sse_mm_cvtsi32_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_cvtsi32_ss_boundary_max,
                "test_x86_sse_mm_cvtsi32_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_cvtsi32_ss_boundary_zero,
                "test_x86_sse_mm_cvtsi32_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_cvtsi32_ss_boundary_allones,
                "test_x86_sse_mm_cvtsi32_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_cvtsi32_ss_boundary_mixed,
                "test_x86_sse_mm_cvtsi32_ss_boundary_mixed",
            ),
            (test_x86_sse_mm_cvt_si2ss, "test_x86_sse_mm_cvt_si2ss"),
            (test_x86_sse_mm_cvt_si2ss_normal2, "test_x86_sse_mm_cvt_si2ss_normal2"),
            (test_x86_sse_mm_cvt_si2ss_normal3, "test_x86_sse_mm_cvt_si2ss_normal3"),
            (
                test_x86_sse_mm_cvt_si2ss_boundary_min,
                "test_x86_sse_mm_cvt_si2ss_boundary_min",
            ),
            (
                test_x86_sse_mm_cvt_si2ss_boundary_max,
                "test_x86_sse_mm_cvt_si2ss_boundary_max",
            ),
            (
                test_x86_sse_mm_cvt_si2ss_boundary_zero,
                "test_x86_sse_mm_cvt_si2ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_cvt_si2ss_boundary_allones,
                "test_x86_sse_mm_cvt_si2ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_cvt_si2ss_boundary_mixed,
                "test_x86_sse_mm_cvt_si2ss_boundary_mixed",
            ),
            (test_x86_sse_mm_set_ss, "test_x86_sse_mm_set_ss"),
            (test_x86_sse_mm_set1_ps, "test_x86_sse_mm_set1_ps"),
            (test_x86_sse_mm_set_ps1, "test_x86_sse_mm_set_ps1"),
            (test_x86_sse_mm_set_ps, "test_x86_sse_mm_set_ps"),
            (test_x86_sse_mm_setr_ps, "test_x86_sse_mm_setr_ps"),
            (test_x86_sse_mm_setzero_ps, "test_x86_sse_mm_setzero_ps"),
            (test_x86_sse_mm_shuffle_ps, "test_x86_sse_mm_shuffle_ps"),
            (test_x86_sse_mm_shuffle_ps_normal2, "test_x86_sse_mm_shuffle_ps_normal2"),
            (test_x86_sse_mm_shuffle_ps_normal3, "test_x86_sse_mm_shuffle_ps_normal3"),
            (
                test_x86_sse_mm_shuffle_ps_boundary_min,
                "test_x86_sse_mm_shuffle_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_shuffle_ps_boundary_max,
                "test_x86_sse_mm_shuffle_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_shuffle_ps_boundary_zero,
                "test_x86_sse_mm_shuffle_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_shuffle_ps_boundary_allones,
                "test_x86_sse_mm_shuffle_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_shuffle_ps_boundary_mixed,
                "test_x86_sse_mm_shuffle_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_shuffle_ps_asym_min_max,
                "test_x86_sse_mm_shuffle_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_shuffle_ps_asym_max_min,
                "test_x86_sse_mm_shuffle_ps_asym_max_min",
            ),
            (test_x86_sse_mm_shuffle_ps_imm_1, "test_x86_sse_mm_shuffle_ps_imm_1"),
            (test_x86_sse_mm_shuffle_ps_imm_255, "test_x86_sse_mm_shuffle_ps_imm_255"),
            (test_x86_sse_mm_shuffle_ps_imm_31, "test_x86_sse_mm_shuffle_ps_imm_31"),
            (test_x86_sse_mm_shuffle_ps_imm_32, "test_x86_sse_mm_shuffle_ps_imm_32"),
            (test_x86_sse_mm_unpackhi_ps, "test_x86_sse_mm_unpackhi_ps"),
            (
                test_x86_sse_mm_unpackhi_ps_normal2,
                "test_x86_sse_mm_unpackhi_ps_normal2",
            ),
            (
                test_x86_sse_mm_unpackhi_ps_normal3,
                "test_x86_sse_mm_unpackhi_ps_normal3",
            ),
            (
                test_x86_sse_mm_unpackhi_ps_boundary_min,
                "test_x86_sse_mm_unpackhi_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_unpackhi_ps_boundary_max,
                "test_x86_sse_mm_unpackhi_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_unpackhi_ps_boundary_zero,
                "test_x86_sse_mm_unpackhi_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_unpackhi_ps_boundary_allones,
                "test_x86_sse_mm_unpackhi_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_unpackhi_ps_boundary_mixed,
                "test_x86_sse_mm_unpackhi_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_unpackhi_ps_asym_min_max,
                "test_x86_sse_mm_unpackhi_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_unpackhi_ps_asym_max_min,
                "test_x86_sse_mm_unpackhi_ps_asym_max_min",
            ),
            (test_x86_sse_mm_unpacklo_ps, "test_x86_sse_mm_unpacklo_ps"),
            (
                test_x86_sse_mm_unpacklo_ps_normal2,
                "test_x86_sse_mm_unpacklo_ps_normal2",
            ),
            (
                test_x86_sse_mm_unpacklo_ps_normal3,
                "test_x86_sse_mm_unpacklo_ps_normal3",
            ),
            (
                test_x86_sse_mm_unpacklo_ps_boundary_min,
                "test_x86_sse_mm_unpacklo_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_unpacklo_ps_boundary_max,
                "test_x86_sse_mm_unpacklo_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_unpacklo_ps_boundary_zero,
                "test_x86_sse_mm_unpacklo_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_unpacklo_ps_boundary_allones,
                "test_x86_sse_mm_unpacklo_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_unpacklo_ps_boundary_mixed,
                "test_x86_sse_mm_unpacklo_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_unpacklo_ps_asym_min_max,
                "test_x86_sse_mm_unpacklo_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_unpacklo_ps_asym_max_min,
                "test_x86_sse_mm_unpacklo_ps_asym_max_min",
            ),
            (test_x86_sse_mm_movehl_ps, "test_x86_sse_mm_movehl_ps"),
            (test_x86_sse_mm_movehl_ps_normal2, "test_x86_sse_mm_movehl_ps_normal2"),
            (test_x86_sse_mm_movehl_ps_normal3, "test_x86_sse_mm_movehl_ps_normal3"),
            (
                test_x86_sse_mm_movehl_ps_boundary_min,
                "test_x86_sse_mm_movehl_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_movehl_ps_boundary_max,
                "test_x86_sse_mm_movehl_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_movehl_ps_boundary_zero,
                "test_x86_sse_mm_movehl_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_movehl_ps_boundary_allones,
                "test_x86_sse_mm_movehl_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_movehl_ps_boundary_mixed,
                "test_x86_sse_mm_movehl_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_movehl_ps_asym_min_max,
                "test_x86_sse_mm_movehl_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_movehl_ps_asym_max_min,
                "test_x86_sse_mm_movehl_ps_asym_max_min",
            ),
            (test_x86_sse_mm_movelh_ps, "test_x86_sse_mm_movelh_ps"),
            (test_x86_sse_mm_movelh_ps_normal2, "test_x86_sse_mm_movelh_ps_normal2"),
            (test_x86_sse_mm_movelh_ps_normal3, "test_x86_sse_mm_movelh_ps_normal3"),
            (
                test_x86_sse_mm_movelh_ps_boundary_min,
                "test_x86_sse_mm_movelh_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_movelh_ps_boundary_max,
                "test_x86_sse_mm_movelh_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_movelh_ps_boundary_zero,
                "test_x86_sse_mm_movelh_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_movelh_ps_boundary_allones,
                "test_x86_sse_mm_movelh_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_movelh_ps_boundary_mixed,
                "test_x86_sse_mm_movelh_ps_boundary_mixed",
            ),
            (
                test_x86_sse_mm_movelh_ps_asym_min_max,
                "test_x86_sse_mm_movelh_ps_asym_min_max",
            ),
            (
                test_x86_sse_mm_movelh_ps_asym_max_min,
                "test_x86_sse_mm_movelh_ps_asym_max_min",
            ),
            (test_x86_sse_mm_movemask_ps, "test_x86_sse_mm_movemask_ps"),
            (
                test_x86_sse_mm_movemask_ps_normal2,
                "test_x86_sse_mm_movemask_ps_normal2",
            ),
            (
                test_x86_sse_mm_movemask_ps_normal3,
                "test_x86_sse_mm_movemask_ps_normal3",
            ),
            (
                test_x86_sse_mm_movemask_ps_boundary_min,
                "test_x86_sse_mm_movemask_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_movemask_ps_boundary_max,
                "test_x86_sse_mm_movemask_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_movemask_ps_boundary_zero,
                "test_x86_sse_mm_movemask_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_movemask_ps_boundary_allones,
                "test_x86_sse_mm_movemask_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_movemask_ps_boundary_mixed,
                "test_x86_sse_mm_movemask_ps_boundary_mixed",
            ),
            (test_x86_sse_mm_load_ss, "test_x86_sse_mm_load_ss"),
            (test_x86_sse_mm_load1_ps, "test_x86_sse_mm_load1_ps"),
            (test_x86_sse_mm_load_ps1, "test_x86_sse_mm_load_ps1"),
            (test_x86_sse_mm_load_ps, "test_x86_sse_mm_load_ps"),
            (test_x86_sse_mm_loadu_ps, "test_x86_sse_mm_loadu_ps"),
            (test_x86_sse_mm_loadr_ps, "test_x86_sse_mm_loadr_ps"),
            (test_x86_sse_mm_store_ss, "test_x86_sse_mm_store_ss"),
            (test_x86_sse_mm_store_ss_normal2, "test_x86_sse_mm_store_ss_normal2"),
            (test_x86_sse_mm_store_ss_normal3, "test_x86_sse_mm_store_ss_normal3"),
            (
                test_x86_sse_mm_store_ss_boundary_min,
                "test_x86_sse_mm_store_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_store_ss_boundary_max,
                "test_x86_sse_mm_store_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_store_ss_boundary_zero,
                "test_x86_sse_mm_store_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_store_ss_boundary_allones,
                "test_x86_sse_mm_store_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_store_ss_boundary_mixed,
                "test_x86_sse_mm_store_ss_boundary_mixed",
            ),
            (test_x86_sse_mm_store1_ps, "test_x86_sse_mm_store1_ps"),
            (test_x86_sse_mm_store1_ps_normal2, "test_x86_sse_mm_store1_ps_normal2"),
            (test_x86_sse_mm_store1_ps_normal3, "test_x86_sse_mm_store1_ps_normal3"),
            (
                test_x86_sse_mm_store1_ps_boundary_min,
                "test_x86_sse_mm_store1_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_store1_ps_boundary_max,
                "test_x86_sse_mm_store1_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_store1_ps_boundary_zero,
                "test_x86_sse_mm_store1_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_store1_ps_boundary_allones,
                "test_x86_sse_mm_store1_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_store1_ps_boundary_mixed,
                "test_x86_sse_mm_store1_ps_boundary_mixed",
            ),
            (test_x86_sse_mm_store_ps1, "test_x86_sse_mm_store_ps1"),
            (test_x86_sse_mm_store_ps1_normal2, "test_x86_sse_mm_store_ps1_normal2"),
            (test_x86_sse_mm_store_ps1_normal3, "test_x86_sse_mm_store_ps1_normal3"),
            (
                test_x86_sse_mm_store_ps1_boundary_min,
                "test_x86_sse_mm_store_ps1_boundary_min",
            ),
            (
                test_x86_sse_mm_store_ps1_boundary_max,
                "test_x86_sse_mm_store_ps1_boundary_max",
            ),
            (
                test_x86_sse_mm_store_ps1_boundary_zero,
                "test_x86_sse_mm_store_ps1_boundary_zero",
            ),
            (
                test_x86_sse_mm_store_ps1_boundary_allones,
                "test_x86_sse_mm_store_ps1_boundary_allones",
            ),
            (
                test_x86_sse_mm_store_ps1_boundary_mixed,
                "test_x86_sse_mm_store_ps1_boundary_mixed",
            ),
            (test_x86_sse_mm_store_ps, "test_x86_sse_mm_store_ps"),
            (test_x86_sse_mm_store_ps_normal2, "test_x86_sse_mm_store_ps_normal2"),
            (test_x86_sse_mm_store_ps_normal3, "test_x86_sse_mm_store_ps_normal3"),
            (
                test_x86_sse_mm_store_ps_boundary_min,
                "test_x86_sse_mm_store_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_store_ps_boundary_max,
                "test_x86_sse_mm_store_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_store_ps_boundary_zero,
                "test_x86_sse_mm_store_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_store_ps_boundary_allones,
                "test_x86_sse_mm_store_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_store_ps_boundary_mixed,
                "test_x86_sse_mm_store_ps_boundary_mixed",
            ),
            (test_x86_sse_mm_storeu_ps, "test_x86_sse_mm_storeu_ps"),
            (test_x86_sse_mm_storeu_ps_normal2, "test_x86_sse_mm_storeu_ps_normal2"),
            (test_x86_sse_mm_storeu_ps_normal3, "test_x86_sse_mm_storeu_ps_normal3"),
            (
                test_x86_sse_mm_storeu_ps_boundary_min,
                "test_x86_sse_mm_storeu_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_storeu_ps_boundary_max,
                "test_x86_sse_mm_storeu_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_storeu_ps_boundary_zero,
                "test_x86_sse_mm_storeu_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_storeu_ps_boundary_allones,
                "test_x86_sse_mm_storeu_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_storeu_ps_boundary_mixed,
                "test_x86_sse_mm_storeu_ps_boundary_mixed",
            ),
            (test_x86_sse_mm_storer_ps, "test_x86_sse_mm_storer_ps"),
            (test_x86_sse_mm_storer_ps_normal2, "test_x86_sse_mm_storer_ps_normal2"),
            (test_x86_sse_mm_storer_ps_normal3, "test_x86_sse_mm_storer_ps_normal3"),
            (
                test_x86_sse_mm_storer_ps_boundary_min,
                "test_x86_sse_mm_storer_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_storer_ps_boundary_max,
                "test_x86_sse_mm_storer_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_storer_ps_boundary_zero,
                "test_x86_sse_mm_storer_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_storer_ps_boundary_allones,
                "test_x86_sse_mm_storer_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_storer_ps_boundary_mixed,
                "test_x86_sse_mm_storer_ps_boundary_mixed",
            ),
            (test_x86_sse_mm_move_ss, "test_x86_sse_mm_move_ss"),
            (test_x86_sse_mm_move_ss_normal2, "test_x86_sse_mm_move_ss_normal2"),
            (test_x86_sse_mm_move_ss_normal3, "test_x86_sse_mm_move_ss_normal3"),
            (
                test_x86_sse_mm_move_ss_boundary_min,
                "test_x86_sse_mm_move_ss_boundary_min",
            ),
            (
                test_x86_sse_mm_move_ss_boundary_max,
                "test_x86_sse_mm_move_ss_boundary_max",
            ),
            (
                test_x86_sse_mm_move_ss_boundary_zero,
                "test_x86_sse_mm_move_ss_boundary_zero",
            ),
            (
                test_x86_sse_mm_move_ss_boundary_allones,
                "test_x86_sse_mm_move_ss_boundary_allones",
            ),
            (
                test_x86_sse_mm_move_ss_boundary_mixed,
                "test_x86_sse_mm_move_ss_boundary_mixed",
            ),
            (
                test_x86_sse_mm_move_ss_asym_min_max,
                "test_x86_sse_mm_move_ss_asym_min_max",
            ),
            (
                test_x86_sse_mm_move_ss_asym_max_min,
                "test_x86_sse_mm_move_ss_asym_max_min",
            ),
            (test_x86_sse_mm_sfence, "test_x86_sse_mm_sfence"),
            (test_x86_sse_mm_prefetch, "test_x86_sse_mm_prefetch"),
            (test_x86_sse_mm_prefetch_imm_1, "test_x86_sse_mm_prefetch_imm_1"),
            (test_x86_sse_mm_prefetch_imm_7, "test_x86_sse_mm_prefetch_imm_7"),
            (test_x86_sse_mm_prefetch_imm_3, "test_x86_sse_mm_prefetch_imm_3"),
            (test_x86_sse_mm_undefined_ps, "test_x86_sse_mm_undefined_ps"),
            (test_x86_sse_mm_stream_ps, "test_x86_sse_mm_stream_ps"),
            (test_x86_sse_mm_stream_ps_normal2, "test_x86_sse_mm_stream_ps_normal2"),
            (test_x86_sse_mm_stream_ps_normal3, "test_x86_sse_mm_stream_ps_normal3"),
            (
                test_x86_sse_mm_stream_ps_boundary_min,
                "test_x86_sse_mm_stream_ps_boundary_min",
            ),
            (
                test_x86_sse_mm_stream_ps_boundary_max,
                "test_x86_sse_mm_stream_ps_boundary_max",
            ),
            (
                test_x86_sse_mm_stream_ps_boundary_zero,
                "test_x86_sse_mm_stream_ps_boundary_zero",
            ),
            (
                test_x86_sse_mm_stream_ps_boundary_allones,
                "test_x86_sse_mm_stream_ps_boundary_allones",
            ),
            (
                test_x86_sse_mm_stream_ps_boundary_mixed,
                "test_x86_sse_mm_stream_ps_boundary_mixed",
            ),
        ]
    }
}
