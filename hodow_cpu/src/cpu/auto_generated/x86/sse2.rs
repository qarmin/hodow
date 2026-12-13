mod add;
mod adds;
mod and;
mod andnot;
mod avg;
mod bslli;
mod bsrli;
mod castpd;
mod castps;
mod castsi128;
mod clflush;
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
mod cvtepi32;
mod cvtpd;
mod cvtps;
mod cvtsd;
mod cvtsi128;
mod cvtsi32;
mod cvtss;
mod cvttpd;
mod cvttps;
mod cvttsd;
mod div;
mod extract;
mod insert;
mod lfence;
mod load;
mod load1;
mod loadh;
mod loadl;
mod loadr;
mod loadu;
mod madd;
mod maskmoveu;
mod max;
mod mfence;
mod min;
mod move_;
mod movemask;
mod mul;
mod mulhi;
mod mullo;
mod or;
mod packs;
mod packus;
mod sad;
mod set;
mod set1;
mod setr;
mod setzero;
mod shuffle;
mod shufflehi;
mod shufflelo;
mod sll;
mod slli;
mod sqrt;
mod sra;
mod srai;
mod srl;
mod srli;
mod store;
mod store1;
mod storeh;
mod storel;
mod storer;
mod storeu;
mod stream;
mod sub;
mod subs;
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

use crate::cpu::auto_generated::x86::sse2::add::*;
use crate::cpu::auto_generated::x86::sse2::adds::*;
use crate::cpu::auto_generated::x86::sse2::and::*;
use crate::cpu::auto_generated::x86::sse2::andnot::*;
use crate::cpu::auto_generated::x86::sse2::avg::*;
use crate::cpu::auto_generated::x86::sse2::bslli::*;
use crate::cpu::auto_generated::x86::sse2::bsrli::*;
use crate::cpu::auto_generated::x86::sse2::castpd::*;
use crate::cpu::auto_generated::x86::sse2::castps::*;
use crate::cpu::auto_generated::x86::sse2::castsi128::*;
use crate::cpu::auto_generated::x86::sse2::clflush::*;
use crate::cpu::auto_generated::x86::sse2::cmpeq::*;
use crate::cpu::auto_generated::x86::sse2::cmpge::*;
use crate::cpu::auto_generated::x86::sse2::cmpgt::*;
use crate::cpu::auto_generated::x86::sse2::cmple::*;
use crate::cpu::auto_generated::x86::sse2::cmplt::*;
use crate::cpu::auto_generated::x86::sse2::cmpneq::*;
use crate::cpu::auto_generated::x86::sse2::cmpnge::*;
use crate::cpu::auto_generated::x86::sse2::cmpngt::*;
use crate::cpu::auto_generated::x86::sse2::cmpnle::*;
use crate::cpu::auto_generated::x86::sse2::cmpnlt::*;
use crate::cpu::auto_generated::x86::sse2::cmpord::*;
use crate::cpu::auto_generated::x86::sse2::cmpunord::*;
use crate::cpu::auto_generated::x86::sse2::comieq::*;
use crate::cpu::auto_generated::x86::sse2::comige::*;
use crate::cpu::auto_generated::x86::sse2::comigt::*;
use crate::cpu::auto_generated::x86::sse2::comile::*;
use crate::cpu::auto_generated::x86::sse2::comilt::*;
use crate::cpu::auto_generated::x86::sse2::comineq::*;
use crate::cpu::auto_generated::x86::sse2::cvtepi32::*;
use crate::cpu::auto_generated::x86::sse2::cvtpd::*;
use crate::cpu::auto_generated::x86::sse2::cvtps::*;
use crate::cpu::auto_generated::x86::sse2::cvtsd::*;
use crate::cpu::auto_generated::x86::sse2::cvtsi32::*;
use crate::cpu::auto_generated::x86::sse2::cvtsi128::*;
use crate::cpu::auto_generated::x86::sse2::cvtss::*;
use crate::cpu::auto_generated::x86::sse2::cvttpd::*;
use crate::cpu::auto_generated::x86::sse2::cvttps::*;
use crate::cpu::auto_generated::x86::sse2::cvttsd::*;
use crate::cpu::auto_generated::x86::sse2::div::*;
use crate::cpu::auto_generated::x86::sse2::extract::*;
use crate::cpu::auto_generated::x86::sse2::insert::*;
use crate::cpu::auto_generated::x86::sse2::lfence::*;
use crate::cpu::auto_generated::x86::sse2::load::*;
use crate::cpu::auto_generated::x86::sse2::load1::*;
use crate::cpu::auto_generated::x86::sse2::loadh::*;
use crate::cpu::auto_generated::x86::sse2::loadl::*;
use crate::cpu::auto_generated::x86::sse2::loadr::*;
use crate::cpu::auto_generated::x86::sse2::loadu::*;
use crate::cpu::auto_generated::x86::sse2::madd::*;
use crate::cpu::auto_generated::x86::sse2::maskmoveu::*;
use crate::cpu::auto_generated::x86::sse2::max::*;
use crate::cpu::auto_generated::x86::sse2::mfence::*;
use crate::cpu::auto_generated::x86::sse2::min::*;
use crate::cpu::auto_generated::x86::sse2::move_::*;
use crate::cpu::auto_generated::x86::sse2::movemask::*;
use crate::cpu::auto_generated::x86::sse2::mul::*;
use crate::cpu::auto_generated::x86::sse2::mulhi::*;
use crate::cpu::auto_generated::x86::sse2::mullo::*;
use crate::cpu::auto_generated::x86::sse2::or::*;
use crate::cpu::auto_generated::x86::sse2::packs::*;
use crate::cpu::auto_generated::x86::sse2::packus::*;
use crate::cpu::auto_generated::x86::sse2::sad::*;
use crate::cpu::auto_generated::x86::sse2::set::*;
use crate::cpu::auto_generated::x86::sse2::set1::*;
use crate::cpu::auto_generated::x86::sse2::setr::*;
use crate::cpu::auto_generated::x86::sse2::setzero::*;
use crate::cpu::auto_generated::x86::sse2::shuffle::*;
use crate::cpu::auto_generated::x86::sse2::shufflehi::*;
use crate::cpu::auto_generated::x86::sse2::shufflelo::*;
use crate::cpu::auto_generated::x86::sse2::sll::*;
use crate::cpu::auto_generated::x86::sse2::slli::*;
use crate::cpu::auto_generated::x86::sse2::sqrt::*;
use crate::cpu::auto_generated::x86::sse2::sra::*;
use crate::cpu::auto_generated::x86::sse2::srai::*;
use crate::cpu::auto_generated::x86::sse2::srl::*;
use crate::cpu::auto_generated::x86::sse2::srli::*;
use crate::cpu::auto_generated::x86::sse2::store::*;
use crate::cpu::auto_generated::x86::sse2::store1::*;
use crate::cpu::auto_generated::x86::sse2::storeh::*;
use crate::cpu::auto_generated::x86::sse2::storel::*;
use crate::cpu::auto_generated::x86::sse2::storer::*;
use crate::cpu::auto_generated::x86::sse2::storeu::*;
use crate::cpu::auto_generated::x86::sse2::stream::*;
use crate::cpu::auto_generated::x86::sse2::sub::*;
use crate::cpu::auto_generated::x86::sse2::subs::*;
use crate::cpu::auto_generated::x86::sse2::ucomieq::*;
use crate::cpu::auto_generated::x86::sse2::ucomige::*;
use crate::cpu::auto_generated::x86::sse2::ucomigt::*;
use crate::cpu::auto_generated::x86::sse2::ucomile::*;
use crate::cpu::auto_generated::x86::sse2::ucomilt::*;
use crate::cpu::auto_generated::x86::sse2::ucomineq::*;
use crate::cpu::auto_generated::x86::sse2::undefined::*;
use crate::cpu::auto_generated::x86::sse2::unpackhi::*;
use crate::cpu::auto_generated::x86::sse2::unpacklo::*;
use crate::cpu::auto_generated::x86::sse2::xor::*;

use crate::cpu::{ExtensionTest, TestFunction};

#[allow(non_camel_case_types)]
pub struct SSE2;

impl ExtensionTest for SSE2 {
    fn get_name() -> &'static str {
        "x86::SSE2"
    }

    fn get_tests() -> &'static [(TestFunction, &'static str)] {
        &[
            (test_x86_sse2_mm_clflush, "test_x86_sse2_mm_clflush"),
            (test_x86_sse2_mm_lfence, "test_x86_sse2_mm_lfence"),
            (test_x86_sse2_mm_mfence, "test_x86_sse2_mm_mfence"),
            (test_x86_sse2_mm_add_epi8, "test_x86_sse2_mm_add_epi8"),
            (test_x86_sse2_mm_add_epi8_normal2, "test_x86_sse2_mm_add_epi8_normal2"),
            (test_x86_sse2_mm_add_epi8_normal3, "test_x86_sse2_mm_add_epi8_normal3"),
            (
                test_x86_sse2_mm_add_epi8_boundary_min,
                "test_x86_sse2_mm_add_epi8_boundary_min",
            ),
            (
                test_x86_sse2_mm_add_epi8_boundary_max,
                "test_x86_sse2_mm_add_epi8_boundary_max",
            ),
            (
                test_x86_sse2_mm_add_epi8_boundary_zero,
                "test_x86_sse2_mm_add_epi8_boundary_zero",
            ),
            (
                test_x86_sse2_mm_add_epi8_boundary_allones,
                "test_x86_sse2_mm_add_epi8_boundary_allones",
            ),
            (
                test_x86_sse2_mm_add_epi8_boundary_mixed,
                "test_x86_sse2_mm_add_epi8_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_add_epi8_asym_min_max,
                "test_x86_sse2_mm_add_epi8_asym_min_max",
            ),
            (
                test_x86_sse2_mm_add_epi8_asym_max_min,
                "test_x86_sse2_mm_add_epi8_asym_max_min",
            ),
            (
                test_x86_sse2_mm_add_epi8_prop_commutative,
                "test_x86_sse2_mm_add_epi8_prop_commutative",
            ),
            (
                test_x86_sse2_mm_add_epi8_prop_identity,
                "test_x86_sse2_mm_add_epi8_prop_identity",
            ),
            (test_x86_sse2_mm_add_epi16, "test_x86_sse2_mm_add_epi16"),
            (test_x86_sse2_mm_add_epi16_normal2, "test_x86_sse2_mm_add_epi16_normal2"),
            (test_x86_sse2_mm_add_epi16_normal3, "test_x86_sse2_mm_add_epi16_normal3"),
            (
                test_x86_sse2_mm_add_epi16_boundary_min,
                "test_x86_sse2_mm_add_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_add_epi16_boundary_max,
                "test_x86_sse2_mm_add_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_add_epi16_boundary_zero,
                "test_x86_sse2_mm_add_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_add_epi16_boundary_allones,
                "test_x86_sse2_mm_add_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_add_epi16_boundary_mixed,
                "test_x86_sse2_mm_add_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_add_epi16_asym_min_max,
                "test_x86_sse2_mm_add_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_add_epi16_asym_max_min,
                "test_x86_sse2_mm_add_epi16_asym_max_min",
            ),
            (
                test_x86_sse2_mm_add_epi16_prop_commutative,
                "test_x86_sse2_mm_add_epi16_prop_commutative",
            ),
            (
                test_x86_sse2_mm_add_epi16_prop_identity,
                "test_x86_sse2_mm_add_epi16_prop_identity",
            ),
            (test_x86_sse2_mm_add_epi32, "test_x86_sse2_mm_add_epi32"),
            (test_x86_sse2_mm_add_epi32_normal2, "test_x86_sse2_mm_add_epi32_normal2"),
            (test_x86_sse2_mm_add_epi32_normal3, "test_x86_sse2_mm_add_epi32_normal3"),
            (
                test_x86_sse2_mm_add_epi32_boundary_min,
                "test_x86_sse2_mm_add_epi32_boundary_min",
            ),
            (
                test_x86_sse2_mm_add_epi32_boundary_max,
                "test_x86_sse2_mm_add_epi32_boundary_max",
            ),
            (
                test_x86_sse2_mm_add_epi32_boundary_zero,
                "test_x86_sse2_mm_add_epi32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_add_epi32_boundary_allones,
                "test_x86_sse2_mm_add_epi32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_add_epi32_boundary_mixed,
                "test_x86_sse2_mm_add_epi32_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_add_epi32_asym_min_max,
                "test_x86_sse2_mm_add_epi32_asym_min_max",
            ),
            (
                test_x86_sse2_mm_add_epi32_asym_max_min,
                "test_x86_sse2_mm_add_epi32_asym_max_min",
            ),
            (
                test_x86_sse2_mm_add_epi32_prop_commutative,
                "test_x86_sse2_mm_add_epi32_prop_commutative",
            ),
            (
                test_x86_sse2_mm_add_epi32_prop_identity,
                "test_x86_sse2_mm_add_epi32_prop_identity",
            ),
            (test_x86_sse2_mm_add_epi64, "test_x86_sse2_mm_add_epi64"),
            (test_x86_sse2_mm_add_epi64_normal2, "test_x86_sse2_mm_add_epi64_normal2"),
            (test_x86_sse2_mm_add_epi64_normal3, "test_x86_sse2_mm_add_epi64_normal3"),
            (
                test_x86_sse2_mm_add_epi64_boundary_min,
                "test_x86_sse2_mm_add_epi64_boundary_min",
            ),
            (
                test_x86_sse2_mm_add_epi64_boundary_max,
                "test_x86_sse2_mm_add_epi64_boundary_max",
            ),
            (
                test_x86_sse2_mm_add_epi64_boundary_zero,
                "test_x86_sse2_mm_add_epi64_boundary_zero",
            ),
            (
                test_x86_sse2_mm_add_epi64_boundary_allones,
                "test_x86_sse2_mm_add_epi64_boundary_allones",
            ),
            (
                test_x86_sse2_mm_add_epi64_boundary_mixed,
                "test_x86_sse2_mm_add_epi64_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_add_epi64_asym_min_max,
                "test_x86_sse2_mm_add_epi64_asym_min_max",
            ),
            (
                test_x86_sse2_mm_add_epi64_asym_max_min,
                "test_x86_sse2_mm_add_epi64_asym_max_min",
            ),
            (
                test_x86_sse2_mm_add_epi64_prop_commutative,
                "test_x86_sse2_mm_add_epi64_prop_commutative",
            ),
            (
                test_x86_sse2_mm_add_epi64_prop_identity,
                "test_x86_sse2_mm_add_epi64_prop_identity",
            ),
            (test_x86_sse2_mm_adds_epi8, "test_x86_sse2_mm_adds_epi8"),
            (test_x86_sse2_mm_adds_epi8_normal2, "test_x86_sse2_mm_adds_epi8_normal2"),
            (test_x86_sse2_mm_adds_epi8_normal3, "test_x86_sse2_mm_adds_epi8_normal3"),
            (
                test_x86_sse2_mm_adds_epi8_boundary_min,
                "test_x86_sse2_mm_adds_epi8_boundary_min",
            ),
            (
                test_x86_sse2_mm_adds_epi8_boundary_max,
                "test_x86_sse2_mm_adds_epi8_boundary_max",
            ),
            (
                test_x86_sse2_mm_adds_epi8_boundary_zero,
                "test_x86_sse2_mm_adds_epi8_boundary_zero",
            ),
            (
                test_x86_sse2_mm_adds_epi8_boundary_allones,
                "test_x86_sse2_mm_adds_epi8_boundary_allones",
            ),
            (
                test_x86_sse2_mm_adds_epi8_boundary_mixed,
                "test_x86_sse2_mm_adds_epi8_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_adds_epi8_asym_min_max,
                "test_x86_sse2_mm_adds_epi8_asym_min_max",
            ),
            (
                test_x86_sse2_mm_adds_epi8_asym_max_min,
                "test_x86_sse2_mm_adds_epi8_asym_max_min",
            ),
            (
                test_x86_sse2_mm_adds_epi8_prop_commutative,
                "test_x86_sse2_mm_adds_epi8_prop_commutative",
            ),
            (test_x86_sse2_mm_adds_epi16, "test_x86_sse2_mm_adds_epi16"),
            (
                test_x86_sse2_mm_adds_epi16_normal2,
                "test_x86_sse2_mm_adds_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_adds_epi16_normal3,
                "test_x86_sse2_mm_adds_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_adds_epi16_boundary_min,
                "test_x86_sse2_mm_adds_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_adds_epi16_boundary_max,
                "test_x86_sse2_mm_adds_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_adds_epi16_boundary_zero,
                "test_x86_sse2_mm_adds_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_adds_epi16_boundary_allones,
                "test_x86_sse2_mm_adds_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_adds_epi16_boundary_mixed,
                "test_x86_sse2_mm_adds_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_adds_epi16_asym_min_max,
                "test_x86_sse2_mm_adds_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_adds_epi16_asym_max_min,
                "test_x86_sse2_mm_adds_epi16_asym_max_min",
            ),
            (
                test_x86_sse2_mm_adds_epi16_prop_commutative,
                "test_x86_sse2_mm_adds_epi16_prop_commutative",
            ),
            (test_x86_sse2_mm_adds_epu8, "test_x86_sse2_mm_adds_epu8"),
            (test_x86_sse2_mm_adds_epu8_normal2, "test_x86_sse2_mm_adds_epu8_normal2"),
            (test_x86_sse2_mm_adds_epu8_normal3, "test_x86_sse2_mm_adds_epu8_normal3"),
            (
                test_x86_sse2_mm_adds_epu8_boundary_min,
                "test_x86_sse2_mm_adds_epu8_boundary_min",
            ),
            (
                test_x86_sse2_mm_adds_epu8_boundary_max,
                "test_x86_sse2_mm_adds_epu8_boundary_max",
            ),
            (
                test_x86_sse2_mm_adds_epu8_boundary_zero,
                "test_x86_sse2_mm_adds_epu8_boundary_zero",
            ),
            (
                test_x86_sse2_mm_adds_epu8_boundary_allones,
                "test_x86_sse2_mm_adds_epu8_boundary_allones",
            ),
            (
                test_x86_sse2_mm_adds_epu8_boundary_mixed,
                "test_x86_sse2_mm_adds_epu8_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_adds_epu8_asym_min_max,
                "test_x86_sse2_mm_adds_epu8_asym_min_max",
            ),
            (
                test_x86_sse2_mm_adds_epu8_asym_max_min,
                "test_x86_sse2_mm_adds_epu8_asym_max_min",
            ),
            (
                test_x86_sse2_mm_adds_epu8_prop_commutative,
                "test_x86_sse2_mm_adds_epu8_prop_commutative",
            ),
            (test_x86_sse2_mm_adds_epu16, "test_x86_sse2_mm_adds_epu16"),
            (
                test_x86_sse2_mm_adds_epu16_normal2,
                "test_x86_sse2_mm_adds_epu16_normal2",
            ),
            (
                test_x86_sse2_mm_adds_epu16_normal3,
                "test_x86_sse2_mm_adds_epu16_normal3",
            ),
            (
                test_x86_sse2_mm_adds_epu16_boundary_min,
                "test_x86_sse2_mm_adds_epu16_boundary_min",
            ),
            (
                test_x86_sse2_mm_adds_epu16_boundary_max,
                "test_x86_sse2_mm_adds_epu16_boundary_max",
            ),
            (
                test_x86_sse2_mm_adds_epu16_boundary_zero,
                "test_x86_sse2_mm_adds_epu16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_adds_epu16_boundary_allones,
                "test_x86_sse2_mm_adds_epu16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_adds_epu16_boundary_mixed,
                "test_x86_sse2_mm_adds_epu16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_adds_epu16_asym_min_max,
                "test_x86_sse2_mm_adds_epu16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_adds_epu16_asym_max_min,
                "test_x86_sse2_mm_adds_epu16_asym_max_min",
            ),
            (
                test_x86_sse2_mm_adds_epu16_prop_commutative,
                "test_x86_sse2_mm_adds_epu16_prop_commutative",
            ),
            (test_x86_sse2_mm_avg_epu8, "test_x86_sse2_mm_avg_epu8"),
            (test_x86_sse2_mm_avg_epu8_normal2, "test_x86_sse2_mm_avg_epu8_normal2"),
            (test_x86_sse2_mm_avg_epu8_normal3, "test_x86_sse2_mm_avg_epu8_normal3"),
            (
                test_x86_sse2_mm_avg_epu8_boundary_min,
                "test_x86_sse2_mm_avg_epu8_boundary_min",
            ),
            (
                test_x86_sse2_mm_avg_epu8_boundary_max,
                "test_x86_sse2_mm_avg_epu8_boundary_max",
            ),
            (
                test_x86_sse2_mm_avg_epu8_boundary_zero,
                "test_x86_sse2_mm_avg_epu8_boundary_zero",
            ),
            (
                test_x86_sse2_mm_avg_epu8_boundary_allones,
                "test_x86_sse2_mm_avg_epu8_boundary_allones",
            ),
            (
                test_x86_sse2_mm_avg_epu8_boundary_mixed,
                "test_x86_sse2_mm_avg_epu8_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_avg_epu8_asym_min_max,
                "test_x86_sse2_mm_avg_epu8_asym_min_max",
            ),
            (
                test_x86_sse2_mm_avg_epu8_asym_max_min,
                "test_x86_sse2_mm_avg_epu8_asym_max_min",
            ),
            (
                test_x86_sse2_mm_avg_epu8_prop_commutative,
                "test_x86_sse2_mm_avg_epu8_prop_commutative",
            ),
            (test_x86_sse2_mm_avg_epu16, "test_x86_sse2_mm_avg_epu16"),
            (test_x86_sse2_mm_avg_epu16_normal2, "test_x86_sse2_mm_avg_epu16_normal2"),
            (test_x86_sse2_mm_avg_epu16_normal3, "test_x86_sse2_mm_avg_epu16_normal3"),
            (
                test_x86_sse2_mm_avg_epu16_boundary_min,
                "test_x86_sse2_mm_avg_epu16_boundary_min",
            ),
            (
                test_x86_sse2_mm_avg_epu16_boundary_max,
                "test_x86_sse2_mm_avg_epu16_boundary_max",
            ),
            (
                test_x86_sse2_mm_avg_epu16_boundary_zero,
                "test_x86_sse2_mm_avg_epu16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_avg_epu16_boundary_allones,
                "test_x86_sse2_mm_avg_epu16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_avg_epu16_boundary_mixed,
                "test_x86_sse2_mm_avg_epu16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_avg_epu16_asym_min_max,
                "test_x86_sse2_mm_avg_epu16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_avg_epu16_asym_max_min,
                "test_x86_sse2_mm_avg_epu16_asym_max_min",
            ),
            (
                test_x86_sse2_mm_avg_epu16_prop_commutative,
                "test_x86_sse2_mm_avg_epu16_prop_commutative",
            ),
            (test_x86_sse2_mm_madd_epi16, "test_x86_sse2_mm_madd_epi16"),
            (
                test_x86_sse2_mm_madd_epi16_normal2,
                "test_x86_sse2_mm_madd_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_madd_epi16_normal3,
                "test_x86_sse2_mm_madd_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_madd_epi16_boundary_min,
                "test_x86_sse2_mm_madd_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_madd_epi16_boundary_max,
                "test_x86_sse2_mm_madd_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_madd_epi16_boundary_zero,
                "test_x86_sse2_mm_madd_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_madd_epi16_boundary_allones,
                "test_x86_sse2_mm_madd_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_madd_epi16_boundary_mixed,
                "test_x86_sse2_mm_madd_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_madd_epi16_asym_min_max,
                "test_x86_sse2_mm_madd_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_madd_epi16_asym_max_min,
                "test_x86_sse2_mm_madd_epi16_asym_max_min",
            ),
            (test_x86_sse2_mm_max_epi16, "test_x86_sse2_mm_max_epi16"),
            (test_x86_sse2_mm_max_epi16_normal2, "test_x86_sse2_mm_max_epi16_normal2"),
            (test_x86_sse2_mm_max_epi16_normal3, "test_x86_sse2_mm_max_epi16_normal3"),
            (
                test_x86_sse2_mm_max_epi16_boundary_min,
                "test_x86_sse2_mm_max_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_max_epi16_boundary_max,
                "test_x86_sse2_mm_max_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_max_epi16_boundary_zero,
                "test_x86_sse2_mm_max_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_max_epi16_boundary_allones,
                "test_x86_sse2_mm_max_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_max_epi16_boundary_mixed,
                "test_x86_sse2_mm_max_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_max_epi16_asym_min_max,
                "test_x86_sse2_mm_max_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_max_epi16_asym_max_min,
                "test_x86_sse2_mm_max_epi16_asym_max_min",
            ),
            (
                test_x86_sse2_mm_max_epi16_prop_commutative,
                "test_x86_sse2_mm_max_epi16_prop_commutative",
            ),
            (
                test_x86_sse2_mm_max_epi16_prop_idempotent,
                "test_x86_sse2_mm_max_epi16_prop_idempotent",
            ),
            (test_x86_sse2_mm_max_epu8, "test_x86_sse2_mm_max_epu8"),
            (test_x86_sse2_mm_max_epu8_normal2, "test_x86_sse2_mm_max_epu8_normal2"),
            (test_x86_sse2_mm_max_epu8_normal3, "test_x86_sse2_mm_max_epu8_normal3"),
            (
                test_x86_sse2_mm_max_epu8_boundary_min,
                "test_x86_sse2_mm_max_epu8_boundary_min",
            ),
            (
                test_x86_sse2_mm_max_epu8_boundary_max,
                "test_x86_sse2_mm_max_epu8_boundary_max",
            ),
            (
                test_x86_sse2_mm_max_epu8_boundary_zero,
                "test_x86_sse2_mm_max_epu8_boundary_zero",
            ),
            (
                test_x86_sse2_mm_max_epu8_boundary_allones,
                "test_x86_sse2_mm_max_epu8_boundary_allones",
            ),
            (
                test_x86_sse2_mm_max_epu8_boundary_mixed,
                "test_x86_sse2_mm_max_epu8_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_max_epu8_asym_min_max,
                "test_x86_sse2_mm_max_epu8_asym_min_max",
            ),
            (
                test_x86_sse2_mm_max_epu8_asym_max_min,
                "test_x86_sse2_mm_max_epu8_asym_max_min",
            ),
            (
                test_x86_sse2_mm_max_epu8_prop_commutative,
                "test_x86_sse2_mm_max_epu8_prop_commutative",
            ),
            (
                test_x86_sse2_mm_max_epu8_prop_idempotent,
                "test_x86_sse2_mm_max_epu8_prop_idempotent",
            ),
            (test_x86_sse2_mm_min_epi16, "test_x86_sse2_mm_min_epi16"),
            (test_x86_sse2_mm_min_epi16_normal2, "test_x86_sse2_mm_min_epi16_normal2"),
            (test_x86_sse2_mm_min_epi16_normal3, "test_x86_sse2_mm_min_epi16_normal3"),
            (
                test_x86_sse2_mm_min_epi16_boundary_min,
                "test_x86_sse2_mm_min_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_min_epi16_boundary_max,
                "test_x86_sse2_mm_min_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_min_epi16_boundary_zero,
                "test_x86_sse2_mm_min_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_min_epi16_boundary_allones,
                "test_x86_sse2_mm_min_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_min_epi16_boundary_mixed,
                "test_x86_sse2_mm_min_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_min_epi16_asym_min_max,
                "test_x86_sse2_mm_min_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_min_epi16_asym_max_min,
                "test_x86_sse2_mm_min_epi16_asym_max_min",
            ),
            (
                test_x86_sse2_mm_min_epi16_prop_commutative,
                "test_x86_sse2_mm_min_epi16_prop_commutative",
            ),
            (
                test_x86_sse2_mm_min_epi16_prop_idempotent,
                "test_x86_sse2_mm_min_epi16_prop_idempotent",
            ),
            (test_x86_sse2_mm_min_epu8, "test_x86_sse2_mm_min_epu8"),
            (test_x86_sse2_mm_min_epu8_normal2, "test_x86_sse2_mm_min_epu8_normal2"),
            (test_x86_sse2_mm_min_epu8_normal3, "test_x86_sse2_mm_min_epu8_normal3"),
            (
                test_x86_sse2_mm_min_epu8_boundary_min,
                "test_x86_sse2_mm_min_epu8_boundary_min",
            ),
            (
                test_x86_sse2_mm_min_epu8_boundary_max,
                "test_x86_sse2_mm_min_epu8_boundary_max",
            ),
            (
                test_x86_sse2_mm_min_epu8_boundary_zero,
                "test_x86_sse2_mm_min_epu8_boundary_zero",
            ),
            (
                test_x86_sse2_mm_min_epu8_boundary_allones,
                "test_x86_sse2_mm_min_epu8_boundary_allones",
            ),
            (
                test_x86_sse2_mm_min_epu8_boundary_mixed,
                "test_x86_sse2_mm_min_epu8_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_min_epu8_asym_min_max,
                "test_x86_sse2_mm_min_epu8_asym_min_max",
            ),
            (
                test_x86_sse2_mm_min_epu8_asym_max_min,
                "test_x86_sse2_mm_min_epu8_asym_max_min",
            ),
            (
                test_x86_sse2_mm_min_epu8_prop_commutative,
                "test_x86_sse2_mm_min_epu8_prop_commutative",
            ),
            (
                test_x86_sse2_mm_min_epu8_prop_idempotent,
                "test_x86_sse2_mm_min_epu8_prop_idempotent",
            ),
            (test_x86_sse2_mm_mulhi_epi16, "test_x86_sse2_mm_mulhi_epi16"),
            (
                test_x86_sse2_mm_mulhi_epi16_normal2,
                "test_x86_sse2_mm_mulhi_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_mulhi_epi16_normal3,
                "test_x86_sse2_mm_mulhi_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_mulhi_epi16_boundary_min,
                "test_x86_sse2_mm_mulhi_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_mulhi_epi16_boundary_max,
                "test_x86_sse2_mm_mulhi_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_mulhi_epi16_boundary_zero,
                "test_x86_sse2_mm_mulhi_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_mulhi_epi16_boundary_allones,
                "test_x86_sse2_mm_mulhi_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_mulhi_epi16_boundary_mixed,
                "test_x86_sse2_mm_mulhi_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_mulhi_epi16_asym_min_max,
                "test_x86_sse2_mm_mulhi_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_mulhi_epi16_asym_max_min,
                "test_x86_sse2_mm_mulhi_epi16_asym_max_min",
            ),
            (test_x86_sse2_mm_mulhi_epu16, "test_x86_sse2_mm_mulhi_epu16"),
            (
                test_x86_sse2_mm_mulhi_epu16_normal2,
                "test_x86_sse2_mm_mulhi_epu16_normal2",
            ),
            (
                test_x86_sse2_mm_mulhi_epu16_normal3,
                "test_x86_sse2_mm_mulhi_epu16_normal3",
            ),
            (
                test_x86_sse2_mm_mulhi_epu16_boundary_min,
                "test_x86_sse2_mm_mulhi_epu16_boundary_min",
            ),
            (
                test_x86_sse2_mm_mulhi_epu16_boundary_max,
                "test_x86_sse2_mm_mulhi_epu16_boundary_max",
            ),
            (
                test_x86_sse2_mm_mulhi_epu16_boundary_zero,
                "test_x86_sse2_mm_mulhi_epu16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_mulhi_epu16_boundary_allones,
                "test_x86_sse2_mm_mulhi_epu16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_mulhi_epu16_boundary_mixed,
                "test_x86_sse2_mm_mulhi_epu16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_mulhi_epu16_asym_min_max,
                "test_x86_sse2_mm_mulhi_epu16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_mulhi_epu16_asym_max_min,
                "test_x86_sse2_mm_mulhi_epu16_asym_max_min",
            ),
            (test_x86_sse2_mm_mullo_epi16, "test_x86_sse2_mm_mullo_epi16"),
            (
                test_x86_sse2_mm_mullo_epi16_normal2,
                "test_x86_sse2_mm_mullo_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_mullo_epi16_normal3,
                "test_x86_sse2_mm_mullo_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_mullo_epi16_boundary_min,
                "test_x86_sse2_mm_mullo_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_mullo_epi16_boundary_max,
                "test_x86_sse2_mm_mullo_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_mullo_epi16_boundary_zero,
                "test_x86_sse2_mm_mullo_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_mullo_epi16_boundary_allones,
                "test_x86_sse2_mm_mullo_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_mullo_epi16_boundary_mixed,
                "test_x86_sse2_mm_mullo_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_mullo_epi16_asym_min_max,
                "test_x86_sse2_mm_mullo_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_mullo_epi16_asym_max_min,
                "test_x86_sse2_mm_mullo_epi16_asym_max_min",
            ),
            (
                test_x86_sse2_mm_mullo_epi16_prop_commutative,
                "test_x86_sse2_mm_mullo_epi16_prop_commutative",
            ),
            (test_x86_sse2_mm_mul_epu32, "test_x86_sse2_mm_mul_epu32"),
            (test_x86_sse2_mm_mul_epu32_normal2, "test_x86_sse2_mm_mul_epu32_normal2"),
            (test_x86_sse2_mm_mul_epu32_normal3, "test_x86_sse2_mm_mul_epu32_normal3"),
            (
                test_x86_sse2_mm_mul_epu32_boundary_min,
                "test_x86_sse2_mm_mul_epu32_boundary_min",
            ),
            (
                test_x86_sse2_mm_mul_epu32_boundary_max,
                "test_x86_sse2_mm_mul_epu32_boundary_max",
            ),
            (
                test_x86_sse2_mm_mul_epu32_boundary_zero,
                "test_x86_sse2_mm_mul_epu32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_mul_epu32_boundary_allones,
                "test_x86_sse2_mm_mul_epu32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_mul_epu32_boundary_mixed,
                "test_x86_sse2_mm_mul_epu32_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_mul_epu32_asym_min_max,
                "test_x86_sse2_mm_mul_epu32_asym_min_max",
            ),
            (
                test_x86_sse2_mm_mul_epu32_asym_max_min,
                "test_x86_sse2_mm_mul_epu32_asym_max_min",
            ),
            (test_x86_sse2_mm_sad_epu8, "test_x86_sse2_mm_sad_epu8"),
            (test_x86_sse2_mm_sad_epu8_normal2, "test_x86_sse2_mm_sad_epu8_normal2"),
            (test_x86_sse2_mm_sad_epu8_normal3, "test_x86_sse2_mm_sad_epu8_normal3"),
            (
                test_x86_sse2_mm_sad_epu8_boundary_min,
                "test_x86_sse2_mm_sad_epu8_boundary_min",
            ),
            (
                test_x86_sse2_mm_sad_epu8_boundary_max,
                "test_x86_sse2_mm_sad_epu8_boundary_max",
            ),
            (
                test_x86_sse2_mm_sad_epu8_boundary_zero,
                "test_x86_sse2_mm_sad_epu8_boundary_zero",
            ),
            (
                test_x86_sse2_mm_sad_epu8_boundary_allones,
                "test_x86_sse2_mm_sad_epu8_boundary_allones",
            ),
            (
                test_x86_sse2_mm_sad_epu8_boundary_mixed,
                "test_x86_sse2_mm_sad_epu8_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_sad_epu8_asym_min_max,
                "test_x86_sse2_mm_sad_epu8_asym_min_max",
            ),
            (
                test_x86_sse2_mm_sad_epu8_asym_max_min,
                "test_x86_sse2_mm_sad_epu8_asym_max_min",
            ),
            (test_x86_sse2_mm_sub_epi8, "test_x86_sse2_mm_sub_epi8"),
            (test_x86_sse2_mm_sub_epi8_normal2, "test_x86_sse2_mm_sub_epi8_normal2"),
            (test_x86_sse2_mm_sub_epi8_normal3, "test_x86_sse2_mm_sub_epi8_normal3"),
            (
                test_x86_sse2_mm_sub_epi8_boundary_min,
                "test_x86_sse2_mm_sub_epi8_boundary_min",
            ),
            (
                test_x86_sse2_mm_sub_epi8_boundary_max,
                "test_x86_sse2_mm_sub_epi8_boundary_max",
            ),
            (
                test_x86_sse2_mm_sub_epi8_boundary_zero,
                "test_x86_sse2_mm_sub_epi8_boundary_zero",
            ),
            (
                test_x86_sse2_mm_sub_epi8_boundary_allones,
                "test_x86_sse2_mm_sub_epi8_boundary_allones",
            ),
            (
                test_x86_sse2_mm_sub_epi8_boundary_mixed,
                "test_x86_sse2_mm_sub_epi8_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_sub_epi8_asym_min_max,
                "test_x86_sse2_mm_sub_epi8_asym_min_max",
            ),
            (
                test_x86_sse2_mm_sub_epi8_asym_max_min,
                "test_x86_sse2_mm_sub_epi8_asym_max_min",
            ),
            (
                test_x86_sse2_mm_sub_epi8_prop_self_zero,
                "test_x86_sse2_mm_sub_epi8_prop_self_zero",
            ),
            (test_x86_sse2_mm_sub_epi16, "test_x86_sse2_mm_sub_epi16"),
            (test_x86_sse2_mm_sub_epi16_normal2, "test_x86_sse2_mm_sub_epi16_normal2"),
            (test_x86_sse2_mm_sub_epi16_normal3, "test_x86_sse2_mm_sub_epi16_normal3"),
            (
                test_x86_sse2_mm_sub_epi16_boundary_min,
                "test_x86_sse2_mm_sub_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_sub_epi16_boundary_max,
                "test_x86_sse2_mm_sub_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_sub_epi16_boundary_zero,
                "test_x86_sse2_mm_sub_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_sub_epi16_boundary_allones,
                "test_x86_sse2_mm_sub_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_sub_epi16_boundary_mixed,
                "test_x86_sse2_mm_sub_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_sub_epi16_asym_min_max,
                "test_x86_sse2_mm_sub_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_sub_epi16_asym_max_min,
                "test_x86_sse2_mm_sub_epi16_asym_max_min",
            ),
            (
                test_x86_sse2_mm_sub_epi16_prop_self_zero,
                "test_x86_sse2_mm_sub_epi16_prop_self_zero",
            ),
            (test_x86_sse2_mm_sub_epi32, "test_x86_sse2_mm_sub_epi32"),
            (test_x86_sse2_mm_sub_epi32_normal2, "test_x86_sse2_mm_sub_epi32_normal2"),
            (test_x86_sse2_mm_sub_epi32_normal3, "test_x86_sse2_mm_sub_epi32_normal3"),
            (
                test_x86_sse2_mm_sub_epi32_boundary_min,
                "test_x86_sse2_mm_sub_epi32_boundary_min",
            ),
            (
                test_x86_sse2_mm_sub_epi32_boundary_max,
                "test_x86_sse2_mm_sub_epi32_boundary_max",
            ),
            (
                test_x86_sse2_mm_sub_epi32_boundary_zero,
                "test_x86_sse2_mm_sub_epi32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_sub_epi32_boundary_allones,
                "test_x86_sse2_mm_sub_epi32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_sub_epi32_boundary_mixed,
                "test_x86_sse2_mm_sub_epi32_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_sub_epi32_asym_min_max,
                "test_x86_sse2_mm_sub_epi32_asym_min_max",
            ),
            (
                test_x86_sse2_mm_sub_epi32_asym_max_min,
                "test_x86_sse2_mm_sub_epi32_asym_max_min",
            ),
            (
                test_x86_sse2_mm_sub_epi32_prop_self_zero,
                "test_x86_sse2_mm_sub_epi32_prop_self_zero",
            ),
            (test_x86_sse2_mm_sub_epi64, "test_x86_sse2_mm_sub_epi64"),
            (test_x86_sse2_mm_sub_epi64_normal2, "test_x86_sse2_mm_sub_epi64_normal2"),
            (test_x86_sse2_mm_sub_epi64_normal3, "test_x86_sse2_mm_sub_epi64_normal3"),
            (
                test_x86_sse2_mm_sub_epi64_boundary_min,
                "test_x86_sse2_mm_sub_epi64_boundary_min",
            ),
            (
                test_x86_sse2_mm_sub_epi64_boundary_max,
                "test_x86_sse2_mm_sub_epi64_boundary_max",
            ),
            (
                test_x86_sse2_mm_sub_epi64_boundary_zero,
                "test_x86_sse2_mm_sub_epi64_boundary_zero",
            ),
            (
                test_x86_sse2_mm_sub_epi64_boundary_allones,
                "test_x86_sse2_mm_sub_epi64_boundary_allones",
            ),
            (
                test_x86_sse2_mm_sub_epi64_boundary_mixed,
                "test_x86_sse2_mm_sub_epi64_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_sub_epi64_asym_min_max,
                "test_x86_sse2_mm_sub_epi64_asym_min_max",
            ),
            (
                test_x86_sse2_mm_sub_epi64_asym_max_min,
                "test_x86_sse2_mm_sub_epi64_asym_max_min",
            ),
            (
                test_x86_sse2_mm_sub_epi64_prop_self_zero,
                "test_x86_sse2_mm_sub_epi64_prop_self_zero",
            ),
            (test_x86_sse2_mm_subs_epi8, "test_x86_sse2_mm_subs_epi8"),
            (test_x86_sse2_mm_subs_epi8_normal2, "test_x86_sse2_mm_subs_epi8_normal2"),
            (test_x86_sse2_mm_subs_epi8_normal3, "test_x86_sse2_mm_subs_epi8_normal3"),
            (
                test_x86_sse2_mm_subs_epi8_boundary_min,
                "test_x86_sse2_mm_subs_epi8_boundary_min",
            ),
            (
                test_x86_sse2_mm_subs_epi8_boundary_max,
                "test_x86_sse2_mm_subs_epi8_boundary_max",
            ),
            (
                test_x86_sse2_mm_subs_epi8_boundary_zero,
                "test_x86_sse2_mm_subs_epi8_boundary_zero",
            ),
            (
                test_x86_sse2_mm_subs_epi8_boundary_allones,
                "test_x86_sse2_mm_subs_epi8_boundary_allones",
            ),
            (
                test_x86_sse2_mm_subs_epi8_boundary_mixed,
                "test_x86_sse2_mm_subs_epi8_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_subs_epi8_asym_min_max,
                "test_x86_sse2_mm_subs_epi8_asym_min_max",
            ),
            (
                test_x86_sse2_mm_subs_epi8_asym_max_min,
                "test_x86_sse2_mm_subs_epi8_asym_max_min",
            ),
            (test_x86_sse2_mm_subs_epi16, "test_x86_sse2_mm_subs_epi16"),
            (
                test_x86_sse2_mm_subs_epi16_normal2,
                "test_x86_sse2_mm_subs_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_subs_epi16_normal3,
                "test_x86_sse2_mm_subs_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_subs_epi16_boundary_min,
                "test_x86_sse2_mm_subs_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_subs_epi16_boundary_max,
                "test_x86_sse2_mm_subs_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_subs_epi16_boundary_zero,
                "test_x86_sse2_mm_subs_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_subs_epi16_boundary_allones,
                "test_x86_sse2_mm_subs_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_subs_epi16_boundary_mixed,
                "test_x86_sse2_mm_subs_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_subs_epi16_asym_min_max,
                "test_x86_sse2_mm_subs_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_subs_epi16_asym_max_min,
                "test_x86_sse2_mm_subs_epi16_asym_max_min",
            ),
            (test_x86_sse2_mm_subs_epu8, "test_x86_sse2_mm_subs_epu8"),
            (test_x86_sse2_mm_subs_epu8_normal2, "test_x86_sse2_mm_subs_epu8_normal2"),
            (test_x86_sse2_mm_subs_epu8_normal3, "test_x86_sse2_mm_subs_epu8_normal3"),
            (
                test_x86_sse2_mm_subs_epu8_boundary_min,
                "test_x86_sse2_mm_subs_epu8_boundary_min",
            ),
            (
                test_x86_sse2_mm_subs_epu8_boundary_max,
                "test_x86_sse2_mm_subs_epu8_boundary_max",
            ),
            (
                test_x86_sse2_mm_subs_epu8_boundary_zero,
                "test_x86_sse2_mm_subs_epu8_boundary_zero",
            ),
            (
                test_x86_sse2_mm_subs_epu8_boundary_allones,
                "test_x86_sse2_mm_subs_epu8_boundary_allones",
            ),
            (
                test_x86_sse2_mm_subs_epu8_boundary_mixed,
                "test_x86_sse2_mm_subs_epu8_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_subs_epu8_asym_min_max,
                "test_x86_sse2_mm_subs_epu8_asym_min_max",
            ),
            (
                test_x86_sse2_mm_subs_epu8_asym_max_min,
                "test_x86_sse2_mm_subs_epu8_asym_max_min",
            ),
            (test_x86_sse2_mm_subs_epu16, "test_x86_sse2_mm_subs_epu16"),
            (
                test_x86_sse2_mm_subs_epu16_normal2,
                "test_x86_sse2_mm_subs_epu16_normal2",
            ),
            (
                test_x86_sse2_mm_subs_epu16_normal3,
                "test_x86_sse2_mm_subs_epu16_normal3",
            ),
            (
                test_x86_sse2_mm_subs_epu16_boundary_min,
                "test_x86_sse2_mm_subs_epu16_boundary_min",
            ),
            (
                test_x86_sse2_mm_subs_epu16_boundary_max,
                "test_x86_sse2_mm_subs_epu16_boundary_max",
            ),
            (
                test_x86_sse2_mm_subs_epu16_boundary_zero,
                "test_x86_sse2_mm_subs_epu16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_subs_epu16_boundary_allones,
                "test_x86_sse2_mm_subs_epu16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_subs_epu16_boundary_mixed,
                "test_x86_sse2_mm_subs_epu16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_subs_epu16_asym_min_max,
                "test_x86_sse2_mm_subs_epu16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_subs_epu16_asym_max_min,
                "test_x86_sse2_mm_subs_epu16_asym_max_min",
            ),
            (test_x86_sse2_mm_slli_si128, "test_x86_sse2_mm_slli_si128"),
            (
                test_x86_sse2_mm_slli_si128_normal2,
                "test_x86_sse2_mm_slli_si128_normal2",
            ),
            (
                test_x86_sse2_mm_slli_si128_normal3,
                "test_x86_sse2_mm_slli_si128_normal3",
            ),
            (
                test_x86_sse2_mm_slli_si128_boundary_min,
                "test_x86_sse2_mm_slli_si128_boundary_min",
            ),
            (
                test_x86_sse2_mm_slli_si128_boundary_max,
                "test_x86_sse2_mm_slli_si128_boundary_max",
            ),
            (
                test_x86_sse2_mm_slli_si128_boundary_zero,
                "test_x86_sse2_mm_slli_si128_boundary_zero",
            ),
            (
                test_x86_sse2_mm_slli_si128_boundary_allones,
                "test_x86_sse2_mm_slli_si128_boundary_allones",
            ),
            (
                test_x86_sse2_mm_slli_si128_boundary_mixed,
                "test_x86_sse2_mm_slli_si128_boundary_mixed",
            ),
            (test_x86_sse2_mm_slli_si128_imm_1, "test_x86_sse2_mm_slli_si128_imm_1"),
            (
                test_x86_sse2_mm_slli_si128_imm_255,
                "test_x86_sse2_mm_slli_si128_imm_255",
            ),
            (test_x86_sse2_mm_slli_si128_imm_31, "test_x86_sse2_mm_slli_si128_imm_31"),
            (test_x86_sse2_mm_slli_si128_imm_32, "test_x86_sse2_mm_slli_si128_imm_32"),
            (test_x86_sse2_mm_bslli_si128, "test_x86_sse2_mm_bslli_si128"),
            (
                test_x86_sse2_mm_bslli_si128_normal2,
                "test_x86_sse2_mm_bslli_si128_normal2",
            ),
            (
                test_x86_sse2_mm_bslli_si128_normal3,
                "test_x86_sse2_mm_bslli_si128_normal3",
            ),
            (
                test_x86_sse2_mm_bslli_si128_boundary_min,
                "test_x86_sse2_mm_bslli_si128_boundary_min",
            ),
            (
                test_x86_sse2_mm_bslli_si128_boundary_max,
                "test_x86_sse2_mm_bslli_si128_boundary_max",
            ),
            (
                test_x86_sse2_mm_bslli_si128_boundary_zero,
                "test_x86_sse2_mm_bslli_si128_boundary_zero",
            ),
            (
                test_x86_sse2_mm_bslli_si128_boundary_allones,
                "test_x86_sse2_mm_bslli_si128_boundary_allones",
            ),
            (
                test_x86_sse2_mm_bslli_si128_boundary_mixed,
                "test_x86_sse2_mm_bslli_si128_boundary_mixed",
            ),
            (test_x86_sse2_mm_bslli_si128_imm_1, "test_x86_sse2_mm_bslli_si128_imm_1"),
            (
                test_x86_sse2_mm_bslli_si128_imm_255,
                "test_x86_sse2_mm_bslli_si128_imm_255",
            ),
            (
                test_x86_sse2_mm_bslli_si128_imm_31,
                "test_x86_sse2_mm_bslli_si128_imm_31",
            ),
            (
                test_x86_sse2_mm_bslli_si128_imm_32,
                "test_x86_sse2_mm_bslli_si128_imm_32",
            ),
            (test_x86_sse2_mm_bsrli_si128, "test_x86_sse2_mm_bsrli_si128"),
            (
                test_x86_sse2_mm_bsrli_si128_normal2,
                "test_x86_sse2_mm_bsrli_si128_normal2",
            ),
            (
                test_x86_sse2_mm_bsrli_si128_normal3,
                "test_x86_sse2_mm_bsrli_si128_normal3",
            ),
            (
                test_x86_sse2_mm_bsrli_si128_boundary_min,
                "test_x86_sse2_mm_bsrli_si128_boundary_min",
            ),
            (
                test_x86_sse2_mm_bsrli_si128_boundary_max,
                "test_x86_sse2_mm_bsrli_si128_boundary_max",
            ),
            (
                test_x86_sse2_mm_bsrli_si128_boundary_zero,
                "test_x86_sse2_mm_bsrli_si128_boundary_zero",
            ),
            (
                test_x86_sse2_mm_bsrli_si128_boundary_allones,
                "test_x86_sse2_mm_bsrli_si128_boundary_allones",
            ),
            (
                test_x86_sse2_mm_bsrli_si128_boundary_mixed,
                "test_x86_sse2_mm_bsrli_si128_boundary_mixed",
            ),
            (test_x86_sse2_mm_bsrli_si128_imm_1, "test_x86_sse2_mm_bsrli_si128_imm_1"),
            (
                test_x86_sse2_mm_bsrli_si128_imm_255,
                "test_x86_sse2_mm_bsrli_si128_imm_255",
            ),
            (
                test_x86_sse2_mm_bsrli_si128_imm_31,
                "test_x86_sse2_mm_bsrli_si128_imm_31",
            ),
            (
                test_x86_sse2_mm_bsrli_si128_imm_32,
                "test_x86_sse2_mm_bsrli_si128_imm_32",
            ),
            (test_x86_sse2_mm_slli_epi16, "test_x86_sse2_mm_slli_epi16"),
            (
                test_x86_sse2_mm_slli_epi16_normal2,
                "test_x86_sse2_mm_slli_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_slli_epi16_normal3,
                "test_x86_sse2_mm_slli_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_slli_epi16_boundary_min,
                "test_x86_sse2_mm_slli_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_slli_epi16_boundary_max,
                "test_x86_sse2_mm_slli_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_slli_epi16_boundary_zero,
                "test_x86_sse2_mm_slli_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_slli_epi16_boundary_allones,
                "test_x86_sse2_mm_slli_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_slli_epi16_boundary_mixed,
                "test_x86_sse2_mm_slli_epi16_boundary_mixed",
            ),
            (test_x86_sse2_mm_slli_epi16_imm_1, "test_x86_sse2_mm_slli_epi16_imm_1"),
            (
                test_x86_sse2_mm_slli_epi16_imm_255,
                "test_x86_sse2_mm_slli_epi16_imm_255",
            ),
            (test_x86_sse2_mm_slli_epi16_imm_15, "test_x86_sse2_mm_slli_epi16_imm_15"),
            (test_x86_sse2_mm_slli_epi16_imm_16, "test_x86_sse2_mm_slli_epi16_imm_16"),
            (test_x86_sse2_mm_sll_epi16, "test_x86_sse2_mm_sll_epi16"),
            (test_x86_sse2_mm_sll_epi16_normal2, "test_x86_sse2_mm_sll_epi16_normal2"),
            (test_x86_sse2_mm_sll_epi16_normal3, "test_x86_sse2_mm_sll_epi16_normal3"),
            (
                test_x86_sse2_mm_sll_epi16_boundary_min,
                "test_x86_sse2_mm_sll_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_sll_epi16_boundary_max,
                "test_x86_sse2_mm_sll_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_sll_epi16_boundary_zero,
                "test_x86_sse2_mm_sll_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_sll_epi16_boundary_allones,
                "test_x86_sse2_mm_sll_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_sll_epi16_boundary_mixed,
                "test_x86_sse2_mm_sll_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_sll_epi16_asym_min_max,
                "test_x86_sse2_mm_sll_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_sll_epi16_asym_max_min,
                "test_x86_sse2_mm_sll_epi16_asym_max_min",
            ),
            (test_x86_sse2_mm_slli_epi32, "test_x86_sse2_mm_slli_epi32"),
            (
                test_x86_sse2_mm_slli_epi32_normal2,
                "test_x86_sse2_mm_slli_epi32_normal2",
            ),
            (
                test_x86_sse2_mm_slli_epi32_normal3,
                "test_x86_sse2_mm_slli_epi32_normal3",
            ),
            (
                test_x86_sse2_mm_slli_epi32_boundary_min,
                "test_x86_sse2_mm_slli_epi32_boundary_min",
            ),
            (
                test_x86_sse2_mm_slli_epi32_boundary_max,
                "test_x86_sse2_mm_slli_epi32_boundary_max",
            ),
            (
                test_x86_sse2_mm_slli_epi32_boundary_zero,
                "test_x86_sse2_mm_slli_epi32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_slli_epi32_boundary_allones,
                "test_x86_sse2_mm_slli_epi32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_slli_epi32_boundary_mixed,
                "test_x86_sse2_mm_slli_epi32_boundary_mixed",
            ),
            (test_x86_sse2_mm_slli_epi32_imm_1, "test_x86_sse2_mm_slli_epi32_imm_1"),
            (
                test_x86_sse2_mm_slli_epi32_imm_255,
                "test_x86_sse2_mm_slli_epi32_imm_255",
            ),
            (test_x86_sse2_mm_slli_epi32_imm_31, "test_x86_sse2_mm_slli_epi32_imm_31"),
            (test_x86_sse2_mm_slli_epi32_imm_32, "test_x86_sse2_mm_slli_epi32_imm_32"),
            (test_x86_sse2_mm_sll_epi32, "test_x86_sse2_mm_sll_epi32"),
            (test_x86_sse2_mm_sll_epi32_normal2, "test_x86_sse2_mm_sll_epi32_normal2"),
            (test_x86_sse2_mm_sll_epi32_normal3, "test_x86_sse2_mm_sll_epi32_normal3"),
            (
                test_x86_sse2_mm_sll_epi32_boundary_min,
                "test_x86_sse2_mm_sll_epi32_boundary_min",
            ),
            (
                test_x86_sse2_mm_sll_epi32_boundary_max,
                "test_x86_sse2_mm_sll_epi32_boundary_max",
            ),
            (
                test_x86_sse2_mm_sll_epi32_boundary_zero,
                "test_x86_sse2_mm_sll_epi32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_sll_epi32_boundary_allones,
                "test_x86_sse2_mm_sll_epi32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_sll_epi32_boundary_mixed,
                "test_x86_sse2_mm_sll_epi32_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_sll_epi32_asym_min_max,
                "test_x86_sse2_mm_sll_epi32_asym_min_max",
            ),
            (
                test_x86_sse2_mm_sll_epi32_asym_max_min,
                "test_x86_sse2_mm_sll_epi32_asym_max_min",
            ),
            (test_x86_sse2_mm_slli_epi64, "test_x86_sse2_mm_slli_epi64"),
            (
                test_x86_sse2_mm_slli_epi64_normal2,
                "test_x86_sse2_mm_slli_epi64_normal2",
            ),
            (
                test_x86_sse2_mm_slli_epi64_normal3,
                "test_x86_sse2_mm_slli_epi64_normal3",
            ),
            (
                test_x86_sse2_mm_slli_epi64_boundary_min,
                "test_x86_sse2_mm_slli_epi64_boundary_min",
            ),
            (
                test_x86_sse2_mm_slli_epi64_boundary_max,
                "test_x86_sse2_mm_slli_epi64_boundary_max",
            ),
            (
                test_x86_sse2_mm_slli_epi64_boundary_zero,
                "test_x86_sse2_mm_slli_epi64_boundary_zero",
            ),
            (
                test_x86_sse2_mm_slli_epi64_boundary_allones,
                "test_x86_sse2_mm_slli_epi64_boundary_allones",
            ),
            (
                test_x86_sse2_mm_slli_epi64_boundary_mixed,
                "test_x86_sse2_mm_slli_epi64_boundary_mixed",
            ),
            (test_x86_sse2_mm_slli_epi64_imm_1, "test_x86_sse2_mm_slli_epi64_imm_1"),
            (
                test_x86_sse2_mm_slli_epi64_imm_255,
                "test_x86_sse2_mm_slli_epi64_imm_255",
            ),
            (test_x86_sse2_mm_slli_epi64_imm_63, "test_x86_sse2_mm_slli_epi64_imm_63"),
            (test_x86_sse2_mm_slli_epi64_imm_64, "test_x86_sse2_mm_slli_epi64_imm_64"),
            (test_x86_sse2_mm_sll_epi64, "test_x86_sse2_mm_sll_epi64"),
            (test_x86_sse2_mm_sll_epi64_normal2, "test_x86_sse2_mm_sll_epi64_normal2"),
            (test_x86_sse2_mm_sll_epi64_normal3, "test_x86_sse2_mm_sll_epi64_normal3"),
            (
                test_x86_sse2_mm_sll_epi64_boundary_min,
                "test_x86_sse2_mm_sll_epi64_boundary_min",
            ),
            (
                test_x86_sse2_mm_sll_epi64_boundary_max,
                "test_x86_sse2_mm_sll_epi64_boundary_max",
            ),
            (
                test_x86_sse2_mm_sll_epi64_boundary_zero,
                "test_x86_sse2_mm_sll_epi64_boundary_zero",
            ),
            (
                test_x86_sse2_mm_sll_epi64_boundary_allones,
                "test_x86_sse2_mm_sll_epi64_boundary_allones",
            ),
            (
                test_x86_sse2_mm_sll_epi64_boundary_mixed,
                "test_x86_sse2_mm_sll_epi64_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_sll_epi64_asym_min_max,
                "test_x86_sse2_mm_sll_epi64_asym_min_max",
            ),
            (
                test_x86_sse2_mm_sll_epi64_asym_max_min,
                "test_x86_sse2_mm_sll_epi64_asym_max_min",
            ),
            (test_x86_sse2_mm_srai_epi16, "test_x86_sse2_mm_srai_epi16"),
            (
                test_x86_sse2_mm_srai_epi16_normal2,
                "test_x86_sse2_mm_srai_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_srai_epi16_normal3,
                "test_x86_sse2_mm_srai_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_srai_epi16_boundary_min,
                "test_x86_sse2_mm_srai_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_srai_epi16_boundary_max,
                "test_x86_sse2_mm_srai_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_srai_epi16_boundary_zero,
                "test_x86_sse2_mm_srai_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_srai_epi16_boundary_allones,
                "test_x86_sse2_mm_srai_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_srai_epi16_boundary_mixed,
                "test_x86_sse2_mm_srai_epi16_boundary_mixed",
            ),
            (test_x86_sse2_mm_srai_epi16_imm_1, "test_x86_sse2_mm_srai_epi16_imm_1"),
            (
                test_x86_sse2_mm_srai_epi16_imm_255,
                "test_x86_sse2_mm_srai_epi16_imm_255",
            ),
            (test_x86_sse2_mm_srai_epi16_imm_15, "test_x86_sse2_mm_srai_epi16_imm_15"),
            (test_x86_sse2_mm_srai_epi16_imm_16, "test_x86_sse2_mm_srai_epi16_imm_16"),
            (test_x86_sse2_mm_sra_epi16, "test_x86_sse2_mm_sra_epi16"),
            (test_x86_sse2_mm_sra_epi16_normal2, "test_x86_sse2_mm_sra_epi16_normal2"),
            (test_x86_sse2_mm_sra_epi16_normal3, "test_x86_sse2_mm_sra_epi16_normal3"),
            (
                test_x86_sse2_mm_sra_epi16_boundary_min,
                "test_x86_sse2_mm_sra_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_sra_epi16_boundary_max,
                "test_x86_sse2_mm_sra_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_sra_epi16_boundary_zero,
                "test_x86_sse2_mm_sra_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_sra_epi16_boundary_allones,
                "test_x86_sse2_mm_sra_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_sra_epi16_boundary_mixed,
                "test_x86_sse2_mm_sra_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_sra_epi16_asym_min_max,
                "test_x86_sse2_mm_sra_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_sra_epi16_asym_max_min,
                "test_x86_sse2_mm_sra_epi16_asym_max_min",
            ),
            (test_x86_sse2_mm_srai_epi32, "test_x86_sse2_mm_srai_epi32"),
            (
                test_x86_sse2_mm_srai_epi32_normal2,
                "test_x86_sse2_mm_srai_epi32_normal2",
            ),
            (
                test_x86_sse2_mm_srai_epi32_normal3,
                "test_x86_sse2_mm_srai_epi32_normal3",
            ),
            (
                test_x86_sse2_mm_srai_epi32_boundary_min,
                "test_x86_sse2_mm_srai_epi32_boundary_min",
            ),
            (
                test_x86_sse2_mm_srai_epi32_boundary_max,
                "test_x86_sse2_mm_srai_epi32_boundary_max",
            ),
            (
                test_x86_sse2_mm_srai_epi32_boundary_zero,
                "test_x86_sse2_mm_srai_epi32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_srai_epi32_boundary_allones,
                "test_x86_sse2_mm_srai_epi32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_srai_epi32_boundary_mixed,
                "test_x86_sse2_mm_srai_epi32_boundary_mixed",
            ),
            (test_x86_sse2_mm_srai_epi32_imm_1, "test_x86_sse2_mm_srai_epi32_imm_1"),
            (
                test_x86_sse2_mm_srai_epi32_imm_255,
                "test_x86_sse2_mm_srai_epi32_imm_255",
            ),
            (test_x86_sse2_mm_srai_epi32_imm_31, "test_x86_sse2_mm_srai_epi32_imm_31"),
            (test_x86_sse2_mm_srai_epi32_imm_32, "test_x86_sse2_mm_srai_epi32_imm_32"),
            (test_x86_sse2_mm_sra_epi32, "test_x86_sse2_mm_sra_epi32"),
            (test_x86_sse2_mm_sra_epi32_normal2, "test_x86_sse2_mm_sra_epi32_normal2"),
            (test_x86_sse2_mm_sra_epi32_normal3, "test_x86_sse2_mm_sra_epi32_normal3"),
            (
                test_x86_sse2_mm_sra_epi32_boundary_min,
                "test_x86_sse2_mm_sra_epi32_boundary_min",
            ),
            (
                test_x86_sse2_mm_sra_epi32_boundary_max,
                "test_x86_sse2_mm_sra_epi32_boundary_max",
            ),
            (
                test_x86_sse2_mm_sra_epi32_boundary_zero,
                "test_x86_sse2_mm_sra_epi32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_sra_epi32_boundary_allones,
                "test_x86_sse2_mm_sra_epi32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_sra_epi32_boundary_mixed,
                "test_x86_sse2_mm_sra_epi32_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_sra_epi32_asym_min_max,
                "test_x86_sse2_mm_sra_epi32_asym_min_max",
            ),
            (
                test_x86_sse2_mm_sra_epi32_asym_max_min,
                "test_x86_sse2_mm_sra_epi32_asym_max_min",
            ),
            (test_x86_sse2_mm_srli_si128, "test_x86_sse2_mm_srli_si128"),
            (
                test_x86_sse2_mm_srli_si128_normal2,
                "test_x86_sse2_mm_srli_si128_normal2",
            ),
            (
                test_x86_sse2_mm_srli_si128_normal3,
                "test_x86_sse2_mm_srli_si128_normal3",
            ),
            (
                test_x86_sse2_mm_srli_si128_boundary_min,
                "test_x86_sse2_mm_srli_si128_boundary_min",
            ),
            (
                test_x86_sse2_mm_srli_si128_boundary_max,
                "test_x86_sse2_mm_srli_si128_boundary_max",
            ),
            (
                test_x86_sse2_mm_srli_si128_boundary_zero,
                "test_x86_sse2_mm_srli_si128_boundary_zero",
            ),
            (
                test_x86_sse2_mm_srli_si128_boundary_allones,
                "test_x86_sse2_mm_srli_si128_boundary_allones",
            ),
            (
                test_x86_sse2_mm_srli_si128_boundary_mixed,
                "test_x86_sse2_mm_srli_si128_boundary_mixed",
            ),
            (test_x86_sse2_mm_srli_si128_imm_1, "test_x86_sse2_mm_srli_si128_imm_1"),
            (
                test_x86_sse2_mm_srli_si128_imm_255,
                "test_x86_sse2_mm_srli_si128_imm_255",
            ),
            (test_x86_sse2_mm_srli_si128_imm_31, "test_x86_sse2_mm_srli_si128_imm_31"),
            (test_x86_sse2_mm_srli_si128_imm_32, "test_x86_sse2_mm_srli_si128_imm_32"),
            (test_x86_sse2_mm_srli_epi16, "test_x86_sse2_mm_srli_epi16"),
            (
                test_x86_sse2_mm_srli_epi16_normal2,
                "test_x86_sse2_mm_srli_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_srli_epi16_normal3,
                "test_x86_sse2_mm_srli_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_srli_epi16_boundary_min,
                "test_x86_sse2_mm_srli_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_srli_epi16_boundary_max,
                "test_x86_sse2_mm_srli_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_srli_epi16_boundary_zero,
                "test_x86_sse2_mm_srli_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_srli_epi16_boundary_allones,
                "test_x86_sse2_mm_srli_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_srli_epi16_boundary_mixed,
                "test_x86_sse2_mm_srli_epi16_boundary_mixed",
            ),
            (test_x86_sse2_mm_srli_epi16_imm_1, "test_x86_sse2_mm_srli_epi16_imm_1"),
            (
                test_x86_sse2_mm_srli_epi16_imm_255,
                "test_x86_sse2_mm_srli_epi16_imm_255",
            ),
            (test_x86_sse2_mm_srli_epi16_imm_15, "test_x86_sse2_mm_srli_epi16_imm_15"),
            (test_x86_sse2_mm_srli_epi16_imm_16, "test_x86_sse2_mm_srli_epi16_imm_16"),
            (test_x86_sse2_mm_srl_epi16, "test_x86_sse2_mm_srl_epi16"),
            (test_x86_sse2_mm_srl_epi16_normal2, "test_x86_sse2_mm_srl_epi16_normal2"),
            (test_x86_sse2_mm_srl_epi16_normal3, "test_x86_sse2_mm_srl_epi16_normal3"),
            (
                test_x86_sse2_mm_srl_epi16_boundary_min,
                "test_x86_sse2_mm_srl_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_srl_epi16_boundary_max,
                "test_x86_sse2_mm_srl_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_srl_epi16_boundary_zero,
                "test_x86_sse2_mm_srl_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_srl_epi16_boundary_allones,
                "test_x86_sse2_mm_srl_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_srl_epi16_boundary_mixed,
                "test_x86_sse2_mm_srl_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_srl_epi16_asym_min_max,
                "test_x86_sse2_mm_srl_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_srl_epi16_asym_max_min,
                "test_x86_sse2_mm_srl_epi16_asym_max_min",
            ),
            (test_x86_sse2_mm_srli_epi32, "test_x86_sse2_mm_srli_epi32"),
            (
                test_x86_sse2_mm_srli_epi32_normal2,
                "test_x86_sse2_mm_srli_epi32_normal2",
            ),
            (
                test_x86_sse2_mm_srli_epi32_normal3,
                "test_x86_sse2_mm_srli_epi32_normal3",
            ),
            (
                test_x86_sse2_mm_srli_epi32_boundary_min,
                "test_x86_sse2_mm_srli_epi32_boundary_min",
            ),
            (
                test_x86_sse2_mm_srli_epi32_boundary_max,
                "test_x86_sse2_mm_srli_epi32_boundary_max",
            ),
            (
                test_x86_sse2_mm_srli_epi32_boundary_zero,
                "test_x86_sse2_mm_srli_epi32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_srli_epi32_boundary_allones,
                "test_x86_sse2_mm_srli_epi32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_srli_epi32_boundary_mixed,
                "test_x86_sse2_mm_srli_epi32_boundary_mixed",
            ),
            (test_x86_sse2_mm_srli_epi32_imm_1, "test_x86_sse2_mm_srli_epi32_imm_1"),
            (
                test_x86_sse2_mm_srli_epi32_imm_255,
                "test_x86_sse2_mm_srli_epi32_imm_255",
            ),
            (test_x86_sse2_mm_srli_epi32_imm_31, "test_x86_sse2_mm_srli_epi32_imm_31"),
            (test_x86_sse2_mm_srli_epi32_imm_32, "test_x86_sse2_mm_srli_epi32_imm_32"),
            (test_x86_sse2_mm_srl_epi32, "test_x86_sse2_mm_srl_epi32"),
            (test_x86_sse2_mm_srl_epi32_normal2, "test_x86_sse2_mm_srl_epi32_normal2"),
            (test_x86_sse2_mm_srl_epi32_normal3, "test_x86_sse2_mm_srl_epi32_normal3"),
            (
                test_x86_sse2_mm_srl_epi32_boundary_min,
                "test_x86_sse2_mm_srl_epi32_boundary_min",
            ),
            (
                test_x86_sse2_mm_srl_epi32_boundary_max,
                "test_x86_sse2_mm_srl_epi32_boundary_max",
            ),
            (
                test_x86_sse2_mm_srl_epi32_boundary_zero,
                "test_x86_sse2_mm_srl_epi32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_srl_epi32_boundary_allones,
                "test_x86_sse2_mm_srl_epi32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_srl_epi32_boundary_mixed,
                "test_x86_sse2_mm_srl_epi32_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_srl_epi32_asym_min_max,
                "test_x86_sse2_mm_srl_epi32_asym_min_max",
            ),
            (
                test_x86_sse2_mm_srl_epi32_asym_max_min,
                "test_x86_sse2_mm_srl_epi32_asym_max_min",
            ),
            (test_x86_sse2_mm_srli_epi64, "test_x86_sse2_mm_srli_epi64"),
            (
                test_x86_sse2_mm_srli_epi64_normal2,
                "test_x86_sse2_mm_srli_epi64_normal2",
            ),
            (
                test_x86_sse2_mm_srli_epi64_normal3,
                "test_x86_sse2_mm_srli_epi64_normal3",
            ),
            (
                test_x86_sse2_mm_srli_epi64_boundary_min,
                "test_x86_sse2_mm_srli_epi64_boundary_min",
            ),
            (
                test_x86_sse2_mm_srli_epi64_boundary_max,
                "test_x86_sse2_mm_srli_epi64_boundary_max",
            ),
            (
                test_x86_sse2_mm_srli_epi64_boundary_zero,
                "test_x86_sse2_mm_srli_epi64_boundary_zero",
            ),
            (
                test_x86_sse2_mm_srli_epi64_boundary_allones,
                "test_x86_sse2_mm_srli_epi64_boundary_allones",
            ),
            (
                test_x86_sse2_mm_srli_epi64_boundary_mixed,
                "test_x86_sse2_mm_srli_epi64_boundary_mixed",
            ),
            (test_x86_sse2_mm_srli_epi64_imm_1, "test_x86_sse2_mm_srli_epi64_imm_1"),
            (
                test_x86_sse2_mm_srli_epi64_imm_255,
                "test_x86_sse2_mm_srli_epi64_imm_255",
            ),
            (test_x86_sse2_mm_srli_epi64_imm_63, "test_x86_sse2_mm_srli_epi64_imm_63"),
            (test_x86_sse2_mm_srli_epi64_imm_64, "test_x86_sse2_mm_srli_epi64_imm_64"),
            (test_x86_sse2_mm_srl_epi64, "test_x86_sse2_mm_srl_epi64"),
            (test_x86_sse2_mm_srl_epi64_normal2, "test_x86_sse2_mm_srl_epi64_normal2"),
            (test_x86_sse2_mm_srl_epi64_normal3, "test_x86_sse2_mm_srl_epi64_normal3"),
            (
                test_x86_sse2_mm_srl_epi64_boundary_min,
                "test_x86_sse2_mm_srl_epi64_boundary_min",
            ),
            (
                test_x86_sse2_mm_srl_epi64_boundary_max,
                "test_x86_sse2_mm_srl_epi64_boundary_max",
            ),
            (
                test_x86_sse2_mm_srl_epi64_boundary_zero,
                "test_x86_sse2_mm_srl_epi64_boundary_zero",
            ),
            (
                test_x86_sse2_mm_srl_epi64_boundary_allones,
                "test_x86_sse2_mm_srl_epi64_boundary_allones",
            ),
            (
                test_x86_sse2_mm_srl_epi64_boundary_mixed,
                "test_x86_sse2_mm_srl_epi64_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_srl_epi64_asym_min_max,
                "test_x86_sse2_mm_srl_epi64_asym_min_max",
            ),
            (
                test_x86_sse2_mm_srl_epi64_asym_max_min,
                "test_x86_sse2_mm_srl_epi64_asym_max_min",
            ),
            (test_x86_sse2_mm_and_si128, "test_x86_sse2_mm_and_si128"),
            (test_x86_sse2_mm_and_si128_normal2, "test_x86_sse2_mm_and_si128_normal2"),
            (test_x86_sse2_mm_and_si128_normal3, "test_x86_sse2_mm_and_si128_normal3"),
            (
                test_x86_sse2_mm_and_si128_boundary_min,
                "test_x86_sse2_mm_and_si128_boundary_min",
            ),
            (
                test_x86_sse2_mm_and_si128_boundary_max,
                "test_x86_sse2_mm_and_si128_boundary_max",
            ),
            (
                test_x86_sse2_mm_and_si128_boundary_zero,
                "test_x86_sse2_mm_and_si128_boundary_zero",
            ),
            (
                test_x86_sse2_mm_and_si128_boundary_allones,
                "test_x86_sse2_mm_and_si128_boundary_allones",
            ),
            (
                test_x86_sse2_mm_and_si128_boundary_mixed,
                "test_x86_sse2_mm_and_si128_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_and_si128_asym_min_max,
                "test_x86_sse2_mm_and_si128_asym_min_max",
            ),
            (
                test_x86_sse2_mm_and_si128_asym_max_min,
                "test_x86_sse2_mm_and_si128_asym_max_min",
            ),
            (
                test_x86_sse2_mm_and_si128_prop_commutative,
                "test_x86_sse2_mm_and_si128_prop_commutative",
            ),
            (
                test_x86_sse2_mm_and_si128_prop_idempotent,
                "test_x86_sse2_mm_and_si128_prop_idempotent",
            ),
            (test_x86_sse2_mm_andnot_si128, "test_x86_sse2_mm_andnot_si128"),
            (
                test_x86_sse2_mm_andnot_si128_normal2,
                "test_x86_sse2_mm_andnot_si128_normal2",
            ),
            (
                test_x86_sse2_mm_andnot_si128_normal3,
                "test_x86_sse2_mm_andnot_si128_normal3",
            ),
            (
                test_x86_sse2_mm_andnot_si128_boundary_min,
                "test_x86_sse2_mm_andnot_si128_boundary_min",
            ),
            (
                test_x86_sse2_mm_andnot_si128_boundary_max,
                "test_x86_sse2_mm_andnot_si128_boundary_max",
            ),
            (
                test_x86_sse2_mm_andnot_si128_boundary_zero,
                "test_x86_sse2_mm_andnot_si128_boundary_zero",
            ),
            (
                test_x86_sse2_mm_andnot_si128_boundary_allones,
                "test_x86_sse2_mm_andnot_si128_boundary_allones",
            ),
            (
                test_x86_sse2_mm_andnot_si128_boundary_mixed,
                "test_x86_sse2_mm_andnot_si128_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_andnot_si128_asym_min_max,
                "test_x86_sse2_mm_andnot_si128_asym_min_max",
            ),
            (
                test_x86_sse2_mm_andnot_si128_asym_max_min,
                "test_x86_sse2_mm_andnot_si128_asym_max_min",
            ),
            (
                test_x86_sse2_mm_andnot_si128_prop_self_zero,
                "test_x86_sse2_mm_andnot_si128_prop_self_zero",
            ),
            (test_x86_sse2_mm_or_si128, "test_x86_sse2_mm_or_si128"),
            (test_x86_sse2_mm_or_si128_normal2, "test_x86_sse2_mm_or_si128_normal2"),
            (test_x86_sse2_mm_or_si128_normal3, "test_x86_sse2_mm_or_si128_normal3"),
            (
                test_x86_sse2_mm_or_si128_boundary_min,
                "test_x86_sse2_mm_or_si128_boundary_min",
            ),
            (
                test_x86_sse2_mm_or_si128_boundary_max,
                "test_x86_sse2_mm_or_si128_boundary_max",
            ),
            (
                test_x86_sse2_mm_or_si128_boundary_zero,
                "test_x86_sse2_mm_or_si128_boundary_zero",
            ),
            (
                test_x86_sse2_mm_or_si128_boundary_allones,
                "test_x86_sse2_mm_or_si128_boundary_allones",
            ),
            (
                test_x86_sse2_mm_or_si128_boundary_mixed,
                "test_x86_sse2_mm_or_si128_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_or_si128_asym_min_max,
                "test_x86_sse2_mm_or_si128_asym_min_max",
            ),
            (
                test_x86_sse2_mm_or_si128_asym_max_min,
                "test_x86_sse2_mm_or_si128_asym_max_min",
            ),
            (
                test_x86_sse2_mm_or_si128_prop_commutative,
                "test_x86_sse2_mm_or_si128_prop_commutative",
            ),
            (
                test_x86_sse2_mm_or_si128_prop_idempotent,
                "test_x86_sse2_mm_or_si128_prop_idempotent",
            ),
            (
                test_x86_sse2_mm_or_si128_prop_identity,
                "test_x86_sse2_mm_or_si128_prop_identity",
            ),
            (test_x86_sse2_mm_xor_si128, "test_x86_sse2_mm_xor_si128"),
            (test_x86_sse2_mm_xor_si128_normal2, "test_x86_sse2_mm_xor_si128_normal2"),
            (test_x86_sse2_mm_xor_si128_normal3, "test_x86_sse2_mm_xor_si128_normal3"),
            (
                test_x86_sse2_mm_xor_si128_boundary_min,
                "test_x86_sse2_mm_xor_si128_boundary_min",
            ),
            (
                test_x86_sse2_mm_xor_si128_boundary_max,
                "test_x86_sse2_mm_xor_si128_boundary_max",
            ),
            (
                test_x86_sse2_mm_xor_si128_boundary_zero,
                "test_x86_sse2_mm_xor_si128_boundary_zero",
            ),
            (
                test_x86_sse2_mm_xor_si128_boundary_allones,
                "test_x86_sse2_mm_xor_si128_boundary_allones",
            ),
            (
                test_x86_sse2_mm_xor_si128_boundary_mixed,
                "test_x86_sse2_mm_xor_si128_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_xor_si128_asym_min_max,
                "test_x86_sse2_mm_xor_si128_asym_min_max",
            ),
            (
                test_x86_sse2_mm_xor_si128_asym_max_min,
                "test_x86_sse2_mm_xor_si128_asym_max_min",
            ),
            (
                test_x86_sse2_mm_xor_si128_prop_commutative,
                "test_x86_sse2_mm_xor_si128_prop_commutative",
            ),
            (
                test_x86_sse2_mm_xor_si128_prop_self_zero,
                "test_x86_sse2_mm_xor_si128_prop_self_zero",
            ),
            (test_x86_sse2_mm_cmpeq_epi8, "test_x86_sse2_mm_cmpeq_epi8"),
            (
                test_x86_sse2_mm_cmpeq_epi8_normal2,
                "test_x86_sse2_mm_cmpeq_epi8_normal2",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi8_normal3,
                "test_x86_sse2_mm_cmpeq_epi8_normal3",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi8_boundary_min,
                "test_x86_sse2_mm_cmpeq_epi8_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi8_boundary_max,
                "test_x86_sse2_mm_cmpeq_epi8_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi8_boundary_zero,
                "test_x86_sse2_mm_cmpeq_epi8_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi8_boundary_allones,
                "test_x86_sse2_mm_cmpeq_epi8_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi8_boundary_mixed,
                "test_x86_sse2_mm_cmpeq_epi8_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi8_asym_min_max,
                "test_x86_sse2_mm_cmpeq_epi8_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi8_asym_max_min,
                "test_x86_sse2_mm_cmpeq_epi8_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpeq_epi16, "test_x86_sse2_mm_cmpeq_epi16"),
            (
                test_x86_sse2_mm_cmpeq_epi16_normal2,
                "test_x86_sse2_mm_cmpeq_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi16_normal3,
                "test_x86_sse2_mm_cmpeq_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi16_boundary_min,
                "test_x86_sse2_mm_cmpeq_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi16_boundary_max,
                "test_x86_sse2_mm_cmpeq_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi16_boundary_zero,
                "test_x86_sse2_mm_cmpeq_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi16_boundary_allones,
                "test_x86_sse2_mm_cmpeq_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi16_boundary_mixed,
                "test_x86_sse2_mm_cmpeq_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi16_asym_min_max,
                "test_x86_sse2_mm_cmpeq_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi16_asym_max_min,
                "test_x86_sse2_mm_cmpeq_epi16_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpeq_epi32, "test_x86_sse2_mm_cmpeq_epi32"),
            (
                test_x86_sse2_mm_cmpeq_epi32_normal2,
                "test_x86_sse2_mm_cmpeq_epi32_normal2",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi32_normal3,
                "test_x86_sse2_mm_cmpeq_epi32_normal3",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi32_boundary_min,
                "test_x86_sse2_mm_cmpeq_epi32_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi32_boundary_max,
                "test_x86_sse2_mm_cmpeq_epi32_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi32_boundary_zero,
                "test_x86_sse2_mm_cmpeq_epi32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi32_boundary_allones,
                "test_x86_sse2_mm_cmpeq_epi32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi32_boundary_mixed,
                "test_x86_sse2_mm_cmpeq_epi32_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi32_asym_min_max,
                "test_x86_sse2_mm_cmpeq_epi32_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpeq_epi32_asym_max_min,
                "test_x86_sse2_mm_cmpeq_epi32_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpgt_epi8, "test_x86_sse2_mm_cmpgt_epi8"),
            (
                test_x86_sse2_mm_cmpgt_epi8_normal2,
                "test_x86_sse2_mm_cmpgt_epi8_normal2",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi8_normal3,
                "test_x86_sse2_mm_cmpgt_epi8_normal3",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi8_boundary_min,
                "test_x86_sse2_mm_cmpgt_epi8_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi8_boundary_max,
                "test_x86_sse2_mm_cmpgt_epi8_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi8_boundary_zero,
                "test_x86_sse2_mm_cmpgt_epi8_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi8_boundary_allones,
                "test_x86_sse2_mm_cmpgt_epi8_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi8_boundary_mixed,
                "test_x86_sse2_mm_cmpgt_epi8_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi8_asym_min_max,
                "test_x86_sse2_mm_cmpgt_epi8_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi8_asym_max_min,
                "test_x86_sse2_mm_cmpgt_epi8_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpgt_epi16, "test_x86_sse2_mm_cmpgt_epi16"),
            (
                test_x86_sse2_mm_cmpgt_epi16_normal2,
                "test_x86_sse2_mm_cmpgt_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi16_normal3,
                "test_x86_sse2_mm_cmpgt_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi16_boundary_min,
                "test_x86_sse2_mm_cmpgt_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi16_boundary_max,
                "test_x86_sse2_mm_cmpgt_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi16_boundary_zero,
                "test_x86_sse2_mm_cmpgt_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi16_boundary_allones,
                "test_x86_sse2_mm_cmpgt_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi16_boundary_mixed,
                "test_x86_sse2_mm_cmpgt_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi16_asym_min_max,
                "test_x86_sse2_mm_cmpgt_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi16_asym_max_min,
                "test_x86_sse2_mm_cmpgt_epi16_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpgt_epi32, "test_x86_sse2_mm_cmpgt_epi32"),
            (
                test_x86_sse2_mm_cmpgt_epi32_normal2,
                "test_x86_sse2_mm_cmpgt_epi32_normal2",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi32_normal3,
                "test_x86_sse2_mm_cmpgt_epi32_normal3",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi32_boundary_min,
                "test_x86_sse2_mm_cmpgt_epi32_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi32_boundary_max,
                "test_x86_sse2_mm_cmpgt_epi32_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi32_boundary_zero,
                "test_x86_sse2_mm_cmpgt_epi32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi32_boundary_allones,
                "test_x86_sse2_mm_cmpgt_epi32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi32_boundary_mixed,
                "test_x86_sse2_mm_cmpgt_epi32_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi32_asym_min_max,
                "test_x86_sse2_mm_cmpgt_epi32_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpgt_epi32_asym_max_min,
                "test_x86_sse2_mm_cmpgt_epi32_asym_max_min",
            ),
            (test_x86_sse2_mm_cmplt_epi8, "test_x86_sse2_mm_cmplt_epi8"),
            (
                test_x86_sse2_mm_cmplt_epi8_normal2,
                "test_x86_sse2_mm_cmplt_epi8_normal2",
            ),
            (
                test_x86_sse2_mm_cmplt_epi8_normal3,
                "test_x86_sse2_mm_cmplt_epi8_normal3",
            ),
            (
                test_x86_sse2_mm_cmplt_epi8_boundary_min,
                "test_x86_sse2_mm_cmplt_epi8_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmplt_epi8_boundary_max,
                "test_x86_sse2_mm_cmplt_epi8_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmplt_epi8_boundary_zero,
                "test_x86_sse2_mm_cmplt_epi8_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmplt_epi8_boundary_allones,
                "test_x86_sse2_mm_cmplt_epi8_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmplt_epi8_boundary_mixed,
                "test_x86_sse2_mm_cmplt_epi8_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmplt_epi8_asym_min_max,
                "test_x86_sse2_mm_cmplt_epi8_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmplt_epi8_asym_max_min,
                "test_x86_sse2_mm_cmplt_epi8_asym_max_min",
            ),
            (test_x86_sse2_mm_cmplt_epi16, "test_x86_sse2_mm_cmplt_epi16"),
            (
                test_x86_sse2_mm_cmplt_epi16_normal2,
                "test_x86_sse2_mm_cmplt_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_cmplt_epi16_normal3,
                "test_x86_sse2_mm_cmplt_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_cmplt_epi16_boundary_min,
                "test_x86_sse2_mm_cmplt_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmplt_epi16_boundary_max,
                "test_x86_sse2_mm_cmplt_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmplt_epi16_boundary_zero,
                "test_x86_sse2_mm_cmplt_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmplt_epi16_boundary_allones,
                "test_x86_sse2_mm_cmplt_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmplt_epi16_boundary_mixed,
                "test_x86_sse2_mm_cmplt_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmplt_epi16_asym_min_max,
                "test_x86_sse2_mm_cmplt_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmplt_epi16_asym_max_min,
                "test_x86_sse2_mm_cmplt_epi16_asym_max_min",
            ),
            (test_x86_sse2_mm_cmplt_epi32, "test_x86_sse2_mm_cmplt_epi32"),
            (
                test_x86_sse2_mm_cmplt_epi32_normal2,
                "test_x86_sse2_mm_cmplt_epi32_normal2",
            ),
            (
                test_x86_sse2_mm_cmplt_epi32_normal3,
                "test_x86_sse2_mm_cmplt_epi32_normal3",
            ),
            (
                test_x86_sse2_mm_cmplt_epi32_boundary_min,
                "test_x86_sse2_mm_cmplt_epi32_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmplt_epi32_boundary_max,
                "test_x86_sse2_mm_cmplt_epi32_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmplt_epi32_boundary_zero,
                "test_x86_sse2_mm_cmplt_epi32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmplt_epi32_boundary_allones,
                "test_x86_sse2_mm_cmplt_epi32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmplt_epi32_boundary_mixed,
                "test_x86_sse2_mm_cmplt_epi32_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmplt_epi32_asym_min_max,
                "test_x86_sse2_mm_cmplt_epi32_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmplt_epi32_asym_max_min,
                "test_x86_sse2_mm_cmplt_epi32_asym_max_min",
            ),
            (test_x86_sse2_mm_cvtepi32_pd, "test_x86_sse2_mm_cvtepi32_pd"),
            (test_x86_sse2_mm_cvtsi32_sd, "test_x86_sse2_mm_cvtsi32_sd"),
            (
                test_x86_sse2_mm_cvtsi32_sd_normal2,
                "test_x86_sse2_mm_cvtsi32_sd_normal2",
            ),
            (
                test_x86_sse2_mm_cvtsi32_sd_normal3,
                "test_x86_sse2_mm_cvtsi32_sd_normal3",
            ),
            (
                test_x86_sse2_mm_cvtsi32_sd_boundary_min,
                "test_x86_sse2_mm_cvtsi32_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cvtsi32_sd_boundary_max,
                "test_x86_sse2_mm_cvtsi32_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cvtsi32_sd_boundary_zero,
                "test_x86_sse2_mm_cvtsi32_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cvtsi32_sd_boundary_allones,
                "test_x86_sse2_mm_cvtsi32_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cvtsi32_sd_boundary_mixed,
                "test_x86_sse2_mm_cvtsi32_sd_boundary_mixed",
            ),
            (test_x86_sse2_mm_cvtepi32_ps, "test_x86_sse2_mm_cvtepi32_ps"),
            (test_x86_sse2_mm_cvtps_epi32, "test_x86_sse2_mm_cvtps_epi32"),
            (test_x86_sse2_mm_cvtsi32_si128, "test_x86_sse2_mm_cvtsi32_si128"),
            (test_x86_sse2_mm_cvtsi128_si32, "test_x86_sse2_mm_cvtsi128_si32"),
            (
                test_x86_sse2_mm_cvtsi128_si32_normal2,
                "test_x86_sse2_mm_cvtsi128_si32_normal2",
            ),
            (
                test_x86_sse2_mm_cvtsi128_si32_normal3,
                "test_x86_sse2_mm_cvtsi128_si32_normal3",
            ),
            (
                test_x86_sse2_mm_cvtsi128_si32_boundary_min,
                "test_x86_sse2_mm_cvtsi128_si32_boundary_min",
            ),
            (
                test_x86_sse2_mm_cvtsi128_si32_boundary_max,
                "test_x86_sse2_mm_cvtsi128_si32_boundary_max",
            ),
            (
                test_x86_sse2_mm_cvtsi128_si32_boundary_zero,
                "test_x86_sse2_mm_cvtsi128_si32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cvtsi128_si32_boundary_allones,
                "test_x86_sse2_mm_cvtsi128_si32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cvtsi128_si32_boundary_mixed,
                "test_x86_sse2_mm_cvtsi128_si32_boundary_mixed",
            ),
            (test_x86_sse2_mm_set_epi64x, "test_x86_sse2_mm_set_epi64x"),
            (test_x86_sse2_mm_set_epi32, "test_x86_sse2_mm_set_epi32"),
            (test_x86_sse2_mm_set_epi16, "test_x86_sse2_mm_set_epi16"),
            (test_x86_sse2_mm_set_epi8, "test_x86_sse2_mm_set_epi8"),
            (test_x86_sse2_mm_set1_epi64x, "test_x86_sse2_mm_set1_epi64x"),
            (test_x86_sse2_mm_set1_epi32, "test_x86_sse2_mm_set1_epi32"),
            (test_x86_sse2_mm_set1_epi16, "test_x86_sse2_mm_set1_epi16"),
            (test_x86_sse2_mm_set1_epi8, "test_x86_sse2_mm_set1_epi8"),
            (test_x86_sse2_mm_setr_epi32, "test_x86_sse2_mm_setr_epi32"),
            (test_x86_sse2_mm_setr_epi16, "test_x86_sse2_mm_setr_epi16"),
            (test_x86_sse2_mm_setr_epi8, "test_x86_sse2_mm_setr_epi8"),
            (test_x86_sse2_mm_setzero_si128, "test_x86_sse2_mm_setzero_si128"),
            (test_x86_sse2_mm_loadl_epi64, "test_x86_sse2_mm_loadl_epi64"),
            (test_x86_sse2_mm_load_si128, "test_x86_sse2_mm_load_si128"),
            (test_x86_sse2_mm_loadu_si128, "test_x86_sse2_mm_loadu_si128"),
            (test_x86_sse2_mm_maskmoveu_si128, "test_x86_sse2_mm_maskmoveu_si128"),
            (
                test_x86_sse2_mm_maskmoveu_si128_normal2,
                "test_x86_sse2_mm_maskmoveu_si128_normal2",
            ),
            (
                test_x86_sse2_mm_maskmoveu_si128_normal3,
                "test_x86_sse2_mm_maskmoveu_si128_normal3",
            ),
            (
                test_x86_sse2_mm_maskmoveu_si128_boundary_min,
                "test_x86_sse2_mm_maskmoveu_si128_boundary_min",
            ),
            (
                test_x86_sse2_mm_maskmoveu_si128_boundary_max,
                "test_x86_sse2_mm_maskmoveu_si128_boundary_max",
            ),
            (
                test_x86_sse2_mm_maskmoveu_si128_boundary_zero,
                "test_x86_sse2_mm_maskmoveu_si128_boundary_zero",
            ),
            (
                test_x86_sse2_mm_maskmoveu_si128_boundary_allones,
                "test_x86_sse2_mm_maskmoveu_si128_boundary_allones",
            ),
            (
                test_x86_sse2_mm_maskmoveu_si128_boundary_mixed,
                "test_x86_sse2_mm_maskmoveu_si128_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_maskmoveu_si128_asym_min_max,
                "test_x86_sse2_mm_maskmoveu_si128_asym_min_max",
            ),
            (
                test_x86_sse2_mm_maskmoveu_si128_asym_max_min,
                "test_x86_sse2_mm_maskmoveu_si128_asym_max_min",
            ),
            (test_x86_sse2_mm_store_si128, "test_x86_sse2_mm_store_si128"),
            (
                test_x86_sse2_mm_store_si128_normal2,
                "test_x86_sse2_mm_store_si128_normal2",
            ),
            (
                test_x86_sse2_mm_store_si128_normal3,
                "test_x86_sse2_mm_store_si128_normal3",
            ),
            (
                test_x86_sse2_mm_store_si128_boundary_min,
                "test_x86_sse2_mm_store_si128_boundary_min",
            ),
            (
                test_x86_sse2_mm_store_si128_boundary_max,
                "test_x86_sse2_mm_store_si128_boundary_max",
            ),
            (
                test_x86_sse2_mm_store_si128_boundary_zero,
                "test_x86_sse2_mm_store_si128_boundary_zero",
            ),
            (
                test_x86_sse2_mm_store_si128_boundary_allones,
                "test_x86_sse2_mm_store_si128_boundary_allones",
            ),
            (
                test_x86_sse2_mm_store_si128_boundary_mixed,
                "test_x86_sse2_mm_store_si128_boundary_mixed",
            ),
            (test_x86_sse2_mm_storeu_si128, "test_x86_sse2_mm_storeu_si128"),
            (
                test_x86_sse2_mm_storeu_si128_normal2,
                "test_x86_sse2_mm_storeu_si128_normal2",
            ),
            (
                test_x86_sse2_mm_storeu_si128_normal3,
                "test_x86_sse2_mm_storeu_si128_normal3",
            ),
            (
                test_x86_sse2_mm_storeu_si128_boundary_min,
                "test_x86_sse2_mm_storeu_si128_boundary_min",
            ),
            (
                test_x86_sse2_mm_storeu_si128_boundary_max,
                "test_x86_sse2_mm_storeu_si128_boundary_max",
            ),
            (
                test_x86_sse2_mm_storeu_si128_boundary_zero,
                "test_x86_sse2_mm_storeu_si128_boundary_zero",
            ),
            (
                test_x86_sse2_mm_storeu_si128_boundary_allones,
                "test_x86_sse2_mm_storeu_si128_boundary_allones",
            ),
            (
                test_x86_sse2_mm_storeu_si128_boundary_mixed,
                "test_x86_sse2_mm_storeu_si128_boundary_mixed",
            ),
            (test_x86_sse2_mm_storel_epi64, "test_x86_sse2_mm_storel_epi64"),
            (
                test_x86_sse2_mm_storel_epi64_normal2,
                "test_x86_sse2_mm_storel_epi64_normal2",
            ),
            (
                test_x86_sse2_mm_storel_epi64_normal3,
                "test_x86_sse2_mm_storel_epi64_normal3",
            ),
            (
                test_x86_sse2_mm_storel_epi64_boundary_min,
                "test_x86_sse2_mm_storel_epi64_boundary_min",
            ),
            (
                test_x86_sse2_mm_storel_epi64_boundary_max,
                "test_x86_sse2_mm_storel_epi64_boundary_max",
            ),
            (
                test_x86_sse2_mm_storel_epi64_boundary_zero,
                "test_x86_sse2_mm_storel_epi64_boundary_zero",
            ),
            (
                test_x86_sse2_mm_storel_epi64_boundary_allones,
                "test_x86_sse2_mm_storel_epi64_boundary_allones",
            ),
            (
                test_x86_sse2_mm_storel_epi64_boundary_mixed,
                "test_x86_sse2_mm_storel_epi64_boundary_mixed",
            ),
            (test_x86_sse2_mm_stream_si128, "test_x86_sse2_mm_stream_si128"),
            (
                test_x86_sse2_mm_stream_si128_normal2,
                "test_x86_sse2_mm_stream_si128_normal2",
            ),
            (
                test_x86_sse2_mm_stream_si128_normal3,
                "test_x86_sse2_mm_stream_si128_normal3",
            ),
            (
                test_x86_sse2_mm_stream_si128_boundary_min,
                "test_x86_sse2_mm_stream_si128_boundary_min",
            ),
            (
                test_x86_sse2_mm_stream_si128_boundary_max,
                "test_x86_sse2_mm_stream_si128_boundary_max",
            ),
            (
                test_x86_sse2_mm_stream_si128_boundary_zero,
                "test_x86_sse2_mm_stream_si128_boundary_zero",
            ),
            (
                test_x86_sse2_mm_stream_si128_boundary_allones,
                "test_x86_sse2_mm_stream_si128_boundary_allones",
            ),
            (
                test_x86_sse2_mm_stream_si128_boundary_mixed,
                "test_x86_sse2_mm_stream_si128_boundary_mixed",
            ),
            (test_x86_sse2_mm_stream_si32, "test_x86_sse2_mm_stream_si32"),
            (test_x86_sse2_mm_move_epi64, "test_x86_sse2_mm_move_epi64"),
            (
                test_x86_sse2_mm_move_epi64_normal2,
                "test_x86_sse2_mm_move_epi64_normal2",
            ),
            (
                test_x86_sse2_mm_move_epi64_normal3,
                "test_x86_sse2_mm_move_epi64_normal3",
            ),
            (
                test_x86_sse2_mm_move_epi64_boundary_min,
                "test_x86_sse2_mm_move_epi64_boundary_min",
            ),
            (
                test_x86_sse2_mm_move_epi64_boundary_max,
                "test_x86_sse2_mm_move_epi64_boundary_max",
            ),
            (
                test_x86_sse2_mm_move_epi64_boundary_zero,
                "test_x86_sse2_mm_move_epi64_boundary_zero",
            ),
            (
                test_x86_sse2_mm_move_epi64_boundary_allones,
                "test_x86_sse2_mm_move_epi64_boundary_allones",
            ),
            (
                test_x86_sse2_mm_move_epi64_boundary_mixed,
                "test_x86_sse2_mm_move_epi64_boundary_mixed",
            ),
            (test_x86_sse2_mm_packs_epi16, "test_x86_sse2_mm_packs_epi16"),
            (
                test_x86_sse2_mm_packs_epi16_normal2,
                "test_x86_sse2_mm_packs_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_packs_epi16_normal3,
                "test_x86_sse2_mm_packs_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_packs_epi16_boundary_min,
                "test_x86_sse2_mm_packs_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_packs_epi16_boundary_max,
                "test_x86_sse2_mm_packs_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_packs_epi16_boundary_zero,
                "test_x86_sse2_mm_packs_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_packs_epi16_boundary_allones,
                "test_x86_sse2_mm_packs_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_packs_epi16_boundary_mixed,
                "test_x86_sse2_mm_packs_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_packs_epi16_asym_min_max,
                "test_x86_sse2_mm_packs_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_packs_epi16_asym_max_min,
                "test_x86_sse2_mm_packs_epi16_asym_max_min",
            ),
            (test_x86_sse2_mm_packs_epi32, "test_x86_sse2_mm_packs_epi32"),
            (
                test_x86_sse2_mm_packs_epi32_normal2,
                "test_x86_sse2_mm_packs_epi32_normal2",
            ),
            (
                test_x86_sse2_mm_packs_epi32_normal3,
                "test_x86_sse2_mm_packs_epi32_normal3",
            ),
            (
                test_x86_sse2_mm_packs_epi32_boundary_min,
                "test_x86_sse2_mm_packs_epi32_boundary_min",
            ),
            (
                test_x86_sse2_mm_packs_epi32_boundary_max,
                "test_x86_sse2_mm_packs_epi32_boundary_max",
            ),
            (
                test_x86_sse2_mm_packs_epi32_boundary_zero,
                "test_x86_sse2_mm_packs_epi32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_packs_epi32_boundary_allones,
                "test_x86_sse2_mm_packs_epi32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_packs_epi32_boundary_mixed,
                "test_x86_sse2_mm_packs_epi32_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_packs_epi32_asym_min_max,
                "test_x86_sse2_mm_packs_epi32_asym_min_max",
            ),
            (
                test_x86_sse2_mm_packs_epi32_asym_max_min,
                "test_x86_sse2_mm_packs_epi32_asym_max_min",
            ),
            (test_x86_sse2_mm_packus_epi16, "test_x86_sse2_mm_packus_epi16"),
            (
                test_x86_sse2_mm_packus_epi16_normal2,
                "test_x86_sse2_mm_packus_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_packus_epi16_normal3,
                "test_x86_sse2_mm_packus_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_packus_epi16_boundary_min,
                "test_x86_sse2_mm_packus_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_packus_epi16_boundary_max,
                "test_x86_sse2_mm_packus_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_packus_epi16_boundary_zero,
                "test_x86_sse2_mm_packus_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_packus_epi16_boundary_allones,
                "test_x86_sse2_mm_packus_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_packus_epi16_boundary_mixed,
                "test_x86_sse2_mm_packus_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_packus_epi16_asym_min_max,
                "test_x86_sse2_mm_packus_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_packus_epi16_asym_max_min,
                "test_x86_sse2_mm_packus_epi16_asym_max_min",
            ),
            (test_x86_sse2_mm_extract_epi16, "test_x86_sse2_mm_extract_epi16"),
            (
                test_x86_sse2_mm_extract_epi16_normal2,
                "test_x86_sse2_mm_extract_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_extract_epi16_normal3,
                "test_x86_sse2_mm_extract_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_extract_epi16_boundary_min,
                "test_x86_sse2_mm_extract_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_extract_epi16_boundary_max,
                "test_x86_sse2_mm_extract_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_extract_epi16_boundary_zero,
                "test_x86_sse2_mm_extract_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_extract_epi16_boundary_allones,
                "test_x86_sse2_mm_extract_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_extract_epi16_boundary_mixed,
                "test_x86_sse2_mm_extract_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_extract_epi16_imm_1,
                "test_x86_sse2_mm_extract_epi16_imm_1",
            ),
            (
                test_x86_sse2_mm_extract_epi16_imm_7,
                "test_x86_sse2_mm_extract_epi16_imm_7",
            ),
            (
                test_x86_sse2_mm_extract_epi16_imm_3,
                "test_x86_sse2_mm_extract_epi16_imm_3",
            ),
            (test_x86_sse2_mm_insert_epi16, "test_x86_sse2_mm_insert_epi16"),
            (
                test_x86_sse2_mm_insert_epi16_normal2,
                "test_x86_sse2_mm_insert_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_insert_epi16_normal3,
                "test_x86_sse2_mm_insert_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_insert_epi16_boundary_min,
                "test_x86_sse2_mm_insert_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_insert_epi16_boundary_max,
                "test_x86_sse2_mm_insert_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_insert_epi16_boundary_zero,
                "test_x86_sse2_mm_insert_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_insert_epi16_boundary_allones,
                "test_x86_sse2_mm_insert_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_insert_epi16_boundary_mixed,
                "test_x86_sse2_mm_insert_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_insert_epi16_imm_1,
                "test_x86_sse2_mm_insert_epi16_imm_1",
            ),
            (
                test_x86_sse2_mm_insert_epi16_imm_7,
                "test_x86_sse2_mm_insert_epi16_imm_7",
            ),
            (
                test_x86_sse2_mm_insert_epi16_imm_3,
                "test_x86_sse2_mm_insert_epi16_imm_3",
            ),
            (test_x86_sse2_mm_movemask_epi8, "test_x86_sse2_mm_movemask_epi8"),
            (
                test_x86_sse2_mm_movemask_epi8_normal2,
                "test_x86_sse2_mm_movemask_epi8_normal2",
            ),
            (
                test_x86_sse2_mm_movemask_epi8_normal3,
                "test_x86_sse2_mm_movemask_epi8_normal3",
            ),
            (
                test_x86_sse2_mm_movemask_epi8_boundary_min,
                "test_x86_sse2_mm_movemask_epi8_boundary_min",
            ),
            (
                test_x86_sse2_mm_movemask_epi8_boundary_max,
                "test_x86_sse2_mm_movemask_epi8_boundary_max",
            ),
            (
                test_x86_sse2_mm_movemask_epi8_boundary_zero,
                "test_x86_sse2_mm_movemask_epi8_boundary_zero",
            ),
            (
                test_x86_sse2_mm_movemask_epi8_boundary_allones,
                "test_x86_sse2_mm_movemask_epi8_boundary_allones",
            ),
            (
                test_x86_sse2_mm_movemask_epi8_boundary_mixed,
                "test_x86_sse2_mm_movemask_epi8_boundary_mixed",
            ),
            (test_x86_sse2_mm_shuffle_epi32, "test_x86_sse2_mm_shuffle_epi32"),
            (
                test_x86_sse2_mm_shuffle_epi32_normal2,
                "test_x86_sse2_mm_shuffle_epi32_normal2",
            ),
            (
                test_x86_sse2_mm_shuffle_epi32_normal3,
                "test_x86_sse2_mm_shuffle_epi32_normal3",
            ),
            (
                test_x86_sse2_mm_shuffle_epi32_boundary_min,
                "test_x86_sse2_mm_shuffle_epi32_boundary_min",
            ),
            (
                test_x86_sse2_mm_shuffle_epi32_boundary_max,
                "test_x86_sse2_mm_shuffle_epi32_boundary_max",
            ),
            (
                test_x86_sse2_mm_shuffle_epi32_boundary_zero,
                "test_x86_sse2_mm_shuffle_epi32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_shuffle_epi32_boundary_allones,
                "test_x86_sse2_mm_shuffle_epi32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_shuffle_epi32_boundary_mixed,
                "test_x86_sse2_mm_shuffle_epi32_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_shuffle_epi32_imm_1,
                "test_x86_sse2_mm_shuffle_epi32_imm_1",
            ),
            (
                test_x86_sse2_mm_shuffle_epi32_imm_255,
                "test_x86_sse2_mm_shuffle_epi32_imm_255",
            ),
            (
                test_x86_sse2_mm_shuffle_epi32_imm_31,
                "test_x86_sse2_mm_shuffle_epi32_imm_31",
            ),
            (
                test_x86_sse2_mm_shuffle_epi32_imm_32,
                "test_x86_sse2_mm_shuffle_epi32_imm_32",
            ),
            (test_x86_sse2_mm_shufflehi_epi16, "test_x86_sse2_mm_shufflehi_epi16"),
            (
                test_x86_sse2_mm_shufflehi_epi16_normal2,
                "test_x86_sse2_mm_shufflehi_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_shufflehi_epi16_normal3,
                "test_x86_sse2_mm_shufflehi_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_shufflehi_epi16_boundary_min,
                "test_x86_sse2_mm_shufflehi_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_shufflehi_epi16_boundary_max,
                "test_x86_sse2_mm_shufflehi_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_shufflehi_epi16_boundary_zero,
                "test_x86_sse2_mm_shufflehi_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_shufflehi_epi16_boundary_allones,
                "test_x86_sse2_mm_shufflehi_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_shufflehi_epi16_boundary_mixed,
                "test_x86_sse2_mm_shufflehi_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_shufflehi_epi16_imm_1,
                "test_x86_sse2_mm_shufflehi_epi16_imm_1",
            ),
            (
                test_x86_sse2_mm_shufflehi_epi16_imm_255,
                "test_x86_sse2_mm_shufflehi_epi16_imm_255",
            ),
            (
                test_x86_sse2_mm_shufflehi_epi16_imm_15,
                "test_x86_sse2_mm_shufflehi_epi16_imm_15",
            ),
            (
                test_x86_sse2_mm_shufflehi_epi16_imm_16,
                "test_x86_sse2_mm_shufflehi_epi16_imm_16",
            ),
            (test_x86_sse2_mm_shufflelo_epi16, "test_x86_sse2_mm_shufflelo_epi16"),
            (
                test_x86_sse2_mm_shufflelo_epi16_normal2,
                "test_x86_sse2_mm_shufflelo_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_shufflelo_epi16_normal3,
                "test_x86_sse2_mm_shufflelo_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_shufflelo_epi16_boundary_min,
                "test_x86_sse2_mm_shufflelo_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_shufflelo_epi16_boundary_max,
                "test_x86_sse2_mm_shufflelo_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_shufflelo_epi16_boundary_zero,
                "test_x86_sse2_mm_shufflelo_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_shufflelo_epi16_boundary_allones,
                "test_x86_sse2_mm_shufflelo_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_shufflelo_epi16_boundary_mixed,
                "test_x86_sse2_mm_shufflelo_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_shufflelo_epi16_imm_1,
                "test_x86_sse2_mm_shufflelo_epi16_imm_1",
            ),
            (
                test_x86_sse2_mm_shufflelo_epi16_imm_255,
                "test_x86_sse2_mm_shufflelo_epi16_imm_255",
            ),
            (
                test_x86_sse2_mm_shufflelo_epi16_imm_15,
                "test_x86_sse2_mm_shufflelo_epi16_imm_15",
            ),
            (
                test_x86_sse2_mm_shufflelo_epi16_imm_16,
                "test_x86_sse2_mm_shufflelo_epi16_imm_16",
            ),
            (test_x86_sse2_mm_unpackhi_epi8, "test_x86_sse2_mm_unpackhi_epi8"),
            (
                test_x86_sse2_mm_unpackhi_epi8_normal2,
                "test_x86_sse2_mm_unpackhi_epi8_normal2",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi8_normal3,
                "test_x86_sse2_mm_unpackhi_epi8_normal3",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi8_boundary_min,
                "test_x86_sse2_mm_unpackhi_epi8_boundary_min",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi8_boundary_max,
                "test_x86_sse2_mm_unpackhi_epi8_boundary_max",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi8_boundary_zero,
                "test_x86_sse2_mm_unpackhi_epi8_boundary_zero",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi8_boundary_allones,
                "test_x86_sse2_mm_unpackhi_epi8_boundary_allones",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi8_boundary_mixed,
                "test_x86_sse2_mm_unpackhi_epi8_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi8_asym_min_max,
                "test_x86_sse2_mm_unpackhi_epi8_asym_min_max",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi8_asym_max_min,
                "test_x86_sse2_mm_unpackhi_epi8_asym_max_min",
            ),
            (test_x86_sse2_mm_unpackhi_epi16, "test_x86_sse2_mm_unpackhi_epi16"),
            (
                test_x86_sse2_mm_unpackhi_epi16_normal2,
                "test_x86_sse2_mm_unpackhi_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi16_normal3,
                "test_x86_sse2_mm_unpackhi_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi16_boundary_min,
                "test_x86_sse2_mm_unpackhi_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi16_boundary_max,
                "test_x86_sse2_mm_unpackhi_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi16_boundary_zero,
                "test_x86_sse2_mm_unpackhi_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi16_boundary_allones,
                "test_x86_sse2_mm_unpackhi_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi16_boundary_mixed,
                "test_x86_sse2_mm_unpackhi_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi16_asym_min_max,
                "test_x86_sse2_mm_unpackhi_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi16_asym_max_min,
                "test_x86_sse2_mm_unpackhi_epi16_asym_max_min",
            ),
            (test_x86_sse2_mm_unpackhi_epi32, "test_x86_sse2_mm_unpackhi_epi32"),
            (
                test_x86_sse2_mm_unpackhi_epi32_normal2,
                "test_x86_sse2_mm_unpackhi_epi32_normal2",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi32_normal3,
                "test_x86_sse2_mm_unpackhi_epi32_normal3",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi32_boundary_min,
                "test_x86_sse2_mm_unpackhi_epi32_boundary_min",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi32_boundary_max,
                "test_x86_sse2_mm_unpackhi_epi32_boundary_max",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi32_boundary_zero,
                "test_x86_sse2_mm_unpackhi_epi32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi32_boundary_allones,
                "test_x86_sse2_mm_unpackhi_epi32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi32_boundary_mixed,
                "test_x86_sse2_mm_unpackhi_epi32_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi32_asym_min_max,
                "test_x86_sse2_mm_unpackhi_epi32_asym_min_max",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi32_asym_max_min,
                "test_x86_sse2_mm_unpackhi_epi32_asym_max_min",
            ),
            (test_x86_sse2_mm_unpackhi_epi64, "test_x86_sse2_mm_unpackhi_epi64"),
            (
                test_x86_sse2_mm_unpackhi_epi64_normal2,
                "test_x86_sse2_mm_unpackhi_epi64_normal2",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi64_normal3,
                "test_x86_sse2_mm_unpackhi_epi64_normal3",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi64_boundary_min,
                "test_x86_sse2_mm_unpackhi_epi64_boundary_min",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi64_boundary_max,
                "test_x86_sse2_mm_unpackhi_epi64_boundary_max",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi64_boundary_zero,
                "test_x86_sse2_mm_unpackhi_epi64_boundary_zero",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi64_boundary_allones,
                "test_x86_sse2_mm_unpackhi_epi64_boundary_allones",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi64_boundary_mixed,
                "test_x86_sse2_mm_unpackhi_epi64_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi64_asym_min_max,
                "test_x86_sse2_mm_unpackhi_epi64_asym_min_max",
            ),
            (
                test_x86_sse2_mm_unpackhi_epi64_asym_max_min,
                "test_x86_sse2_mm_unpackhi_epi64_asym_max_min",
            ),
            (test_x86_sse2_mm_unpacklo_epi8, "test_x86_sse2_mm_unpacklo_epi8"),
            (
                test_x86_sse2_mm_unpacklo_epi8_normal2,
                "test_x86_sse2_mm_unpacklo_epi8_normal2",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi8_normal3,
                "test_x86_sse2_mm_unpacklo_epi8_normal3",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi8_boundary_min,
                "test_x86_sse2_mm_unpacklo_epi8_boundary_min",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi8_boundary_max,
                "test_x86_sse2_mm_unpacklo_epi8_boundary_max",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi8_boundary_zero,
                "test_x86_sse2_mm_unpacklo_epi8_boundary_zero",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi8_boundary_allones,
                "test_x86_sse2_mm_unpacklo_epi8_boundary_allones",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi8_boundary_mixed,
                "test_x86_sse2_mm_unpacklo_epi8_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi8_asym_min_max,
                "test_x86_sse2_mm_unpacklo_epi8_asym_min_max",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi8_asym_max_min,
                "test_x86_sse2_mm_unpacklo_epi8_asym_max_min",
            ),
            (test_x86_sse2_mm_unpacklo_epi16, "test_x86_sse2_mm_unpacklo_epi16"),
            (
                test_x86_sse2_mm_unpacklo_epi16_normal2,
                "test_x86_sse2_mm_unpacklo_epi16_normal2",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi16_normal3,
                "test_x86_sse2_mm_unpacklo_epi16_normal3",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi16_boundary_min,
                "test_x86_sse2_mm_unpacklo_epi16_boundary_min",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi16_boundary_max,
                "test_x86_sse2_mm_unpacklo_epi16_boundary_max",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi16_boundary_zero,
                "test_x86_sse2_mm_unpacklo_epi16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi16_boundary_allones,
                "test_x86_sse2_mm_unpacklo_epi16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi16_boundary_mixed,
                "test_x86_sse2_mm_unpacklo_epi16_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi16_asym_min_max,
                "test_x86_sse2_mm_unpacklo_epi16_asym_min_max",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi16_asym_max_min,
                "test_x86_sse2_mm_unpacklo_epi16_asym_max_min",
            ),
            (test_x86_sse2_mm_unpacklo_epi32, "test_x86_sse2_mm_unpacklo_epi32"),
            (
                test_x86_sse2_mm_unpacklo_epi32_normal2,
                "test_x86_sse2_mm_unpacklo_epi32_normal2",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi32_normal3,
                "test_x86_sse2_mm_unpacklo_epi32_normal3",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi32_boundary_min,
                "test_x86_sse2_mm_unpacklo_epi32_boundary_min",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi32_boundary_max,
                "test_x86_sse2_mm_unpacklo_epi32_boundary_max",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi32_boundary_zero,
                "test_x86_sse2_mm_unpacklo_epi32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi32_boundary_allones,
                "test_x86_sse2_mm_unpacklo_epi32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi32_boundary_mixed,
                "test_x86_sse2_mm_unpacklo_epi32_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi32_asym_min_max,
                "test_x86_sse2_mm_unpacklo_epi32_asym_min_max",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi32_asym_max_min,
                "test_x86_sse2_mm_unpacklo_epi32_asym_max_min",
            ),
            (test_x86_sse2_mm_unpacklo_epi64, "test_x86_sse2_mm_unpacklo_epi64"),
            (
                test_x86_sse2_mm_unpacklo_epi64_normal2,
                "test_x86_sse2_mm_unpacklo_epi64_normal2",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi64_normal3,
                "test_x86_sse2_mm_unpacklo_epi64_normal3",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi64_boundary_min,
                "test_x86_sse2_mm_unpacklo_epi64_boundary_min",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi64_boundary_max,
                "test_x86_sse2_mm_unpacklo_epi64_boundary_max",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi64_boundary_zero,
                "test_x86_sse2_mm_unpacklo_epi64_boundary_zero",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi64_boundary_allones,
                "test_x86_sse2_mm_unpacklo_epi64_boundary_allones",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi64_boundary_mixed,
                "test_x86_sse2_mm_unpacklo_epi64_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi64_asym_min_max,
                "test_x86_sse2_mm_unpacklo_epi64_asym_min_max",
            ),
            (
                test_x86_sse2_mm_unpacklo_epi64_asym_max_min,
                "test_x86_sse2_mm_unpacklo_epi64_asym_max_min",
            ),
            (test_x86_sse2_mm_add_sd, "test_x86_sse2_mm_add_sd"),
            (test_x86_sse2_mm_add_sd_normal2, "test_x86_sse2_mm_add_sd_normal2"),
            (test_x86_sse2_mm_add_sd_normal3, "test_x86_sse2_mm_add_sd_normal3"),
            (
                test_x86_sse2_mm_add_sd_boundary_min,
                "test_x86_sse2_mm_add_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_add_sd_boundary_max,
                "test_x86_sse2_mm_add_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_add_sd_boundary_zero,
                "test_x86_sse2_mm_add_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_add_sd_boundary_allones,
                "test_x86_sse2_mm_add_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_add_sd_boundary_mixed,
                "test_x86_sse2_mm_add_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_add_sd_asym_min_max,
                "test_x86_sse2_mm_add_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_add_sd_asym_max_min,
                "test_x86_sse2_mm_add_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_add_pd, "test_x86_sse2_mm_add_pd"),
            (test_x86_sse2_mm_add_pd_normal2, "test_x86_sse2_mm_add_pd_normal2"),
            (test_x86_sse2_mm_add_pd_normal3, "test_x86_sse2_mm_add_pd_normal3"),
            (
                test_x86_sse2_mm_add_pd_boundary_min,
                "test_x86_sse2_mm_add_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_add_pd_boundary_max,
                "test_x86_sse2_mm_add_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_add_pd_boundary_zero,
                "test_x86_sse2_mm_add_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_add_pd_boundary_allones,
                "test_x86_sse2_mm_add_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_add_pd_boundary_mixed,
                "test_x86_sse2_mm_add_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_add_pd_asym_min_max,
                "test_x86_sse2_mm_add_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_add_pd_asym_max_min,
                "test_x86_sse2_mm_add_pd_asym_max_min",
            ),
            (
                test_x86_sse2_mm_add_pd_prop_commutative,
                "test_x86_sse2_mm_add_pd_prop_commutative",
            ),
            (
                test_x86_sse2_mm_add_pd_prop_identity,
                "test_x86_sse2_mm_add_pd_prop_identity",
            ),
            (test_x86_sse2_mm_div_sd, "test_x86_sse2_mm_div_sd"),
            (test_x86_sse2_mm_div_sd_normal2, "test_x86_sse2_mm_div_sd_normal2"),
            (test_x86_sse2_mm_div_sd_normal3, "test_x86_sse2_mm_div_sd_normal3"),
            (
                test_x86_sse2_mm_div_sd_boundary_min,
                "test_x86_sse2_mm_div_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_div_sd_boundary_max,
                "test_x86_sse2_mm_div_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_div_sd_boundary_zero,
                "test_x86_sse2_mm_div_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_div_sd_boundary_allones,
                "test_x86_sse2_mm_div_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_div_sd_boundary_mixed,
                "test_x86_sse2_mm_div_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_div_sd_asym_min_max,
                "test_x86_sse2_mm_div_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_div_sd_asym_max_min,
                "test_x86_sse2_mm_div_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_div_pd, "test_x86_sse2_mm_div_pd"),
            (test_x86_sse2_mm_div_pd_normal2, "test_x86_sse2_mm_div_pd_normal2"),
            (test_x86_sse2_mm_div_pd_normal3, "test_x86_sse2_mm_div_pd_normal3"),
            (
                test_x86_sse2_mm_div_pd_boundary_min,
                "test_x86_sse2_mm_div_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_div_pd_boundary_max,
                "test_x86_sse2_mm_div_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_div_pd_boundary_zero,
                "test_x86_sse2_mm_div_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_div_pd_boundary_allones,
                "test_x86_sse2_mm_div_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_div_pd_boundary_mixed,
                "test_x86_sse2_mm_div_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_div_pd_asym_min_max,
                "test_x86_sse2_mm_div_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_div_pd_asym_max_min,
                "test_x86_sse2_mm_div_pd_asym_max_min",
            ),
            (test_x86_sse2_mm_max_sd, "test_x86_sse2_mm_max_sd"),
            (test_x86_sse2_mm_max_sd_normal2, "test_x86_sse2_mm_max_sd_normal2"),
            (test_x86_sse2_mm_max_sd_normal3, "test_x86_sse2_mm_max_sd_normal3"),
            (
                test_x86_sse2_mm_max_sd_boundary_min,
                "test_x86_sse2_mm_max_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_max_sd_boundary_max,
                "test_x86_sse2_mm_max_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_max_sd_boundary_zero,
                "test_x86_sse2_mm_max_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_max_sd_boundary_allones,
                "test_x86_sse2_mm_max_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_max_sd_boundary_mixed,
                "test_x86_sse2_mm_max_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_max_sd_asym_min_max,
                "test_x86_sse2_mm_max_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_max_sd_asym_max_min,
                "test_x86_sse2_mm_max_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_max_pd, "test_x86_sse2_mm_max_pd"),
            (test_x86_sse2_mm_max_pd_normal2, "test_x86_sse2_mm_max_pd_normal2"),
            (test_x86_sse2_mm_max_pd_normal3, "test_x86_sse2_mm_max_pd_normal3"),
            (
                test_x86_sse2_mm_max_pd_boundary_min,
                "test_x86_sse2_mm_max_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_max_pd_boundary_max,
                "test_x86_sse2_mm_max_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_max_pd_boundary_zero,
                "test_x86_sse2_mm_max_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_max_pd_boundary_allones,
                "test_x86_sse2_mm_max_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_max_pd_boundary_mixed,
                "test_x86_sse2_mm_max_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_max_pd_asym_min_max,
                "test_x86_sse2_mm_max_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_max_pd_asym_max_min,
                "test_x86_sse2_mm_max_pd_asym_max_min",
            ),
            (
                test_x86_sse2_mm_max_pd_prop_commutative,
                "test_x86_sse2_mm_max_pd_prop_commutative",
            ),
            (
                test_x86_sse2_mm_max_pd_prop_idempotent,
                "test_x86_sse2_mm_max_pd_prop_idempotent",
            ),
            (test_x86_sse2_mm_min_sd, "test_x86_sse2_mm_min_sd"),
            (test_x86_sse2_mm_min_sd_normal2, "test_x86_sse2_mm_min_sd_normal2"),
            (test_x86_sse2_mm_min_sd_normal3, "test_x86_sse2_mm_min_sd_normal3"),
            (
                test_x86_sse2_mm_min_sd_boundary_min,
                "test_x86_sse2_mm_min_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_min_sd_boundary_max,
                "test_x86_sse2_mm_min_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_min_sd_boundary_zero,
                "test_x86_sse2_mm_min_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_min_sd_boundary_allones,
                "test_x86_sse2_mm_min_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_min_sd_boundary_mixed,
                "test_x86_sse2_mm_min_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_min_sd_asym_min_max,
                "test_x86_sse2_mm_min_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_min_sd_asym_max_min,
                "test_x86_sse2_mm_min_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_min_pd, "test_x86_sse2_mm_min_pd"),
            (test_x86_sse2_mm_min_pd_normal2, "test_x86_sse2_mm_min_pd_normal2"),
            (test_x86_sse2_mm_min_pd_normal3, "test_x86_sse2_mm_min_pd_normal3"),
            (
                test_x86_sse2_mm_min_pd_boundary_min,
                "test_x86_sse2_mm_min_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_min_pd_boundary_max,
                "test_x86_sse2_mm_min_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_min_pd_boundary_zero,
                "test_x86_sse2_mm_min_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_min_pd_boundary_allones,
                "test_x86_sse2_mm_min_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_min_pd_boundary_mixed,
                "test_x86_sse2_mm_min_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_min_pd_asym_min_max,
                "test_x86_sse2_mm_min_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_min_pd_asym_max_min,
                "test_x86_sse2_mm_min_pd_asym_max_min",
            ),
            (
                test_x86_sse2_mm_min_pd_prop_commutative,
                "test_x86_sse2_mm_min_pd_prop_commutative",
            ),
            (
                test_x86_sse2_mm_min_pd_prop_idempotent,
                "test_x86_sse2_mm_min_pd_prop_idempotent",
            ),
            (test_x86_sse2_mm_mul_sd, "test_x86_sse2_mm_mul_sd"),
            (test_x86_sse2_mm_mul_sd_normal2, "test_x86_sse2_mm_mul_sd_normal2"),
            (test_x86_sse2_mm_mul_sd_normal3, "test_x86_sse2_mm_mul_sd_normal3"),
            (
                test_x86_sse2_mm_mul_sd_boundary_min,
                "test_x86_sse2_mm_mul_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_mul_sd_boundary_max,
                "test_x86_sse2_mm_mul_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_mul_sd_boundary_zero,
                "test_x86_sse2_mm_mul_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_mul_sd_boundary_allones,
                "test_x86_sse2_mm_mul_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_mul_sd_boundary_mixed,
                "test_x86_sse2_mm_mul_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_mul_sd_asym_min_max,
                "test_x86_sse2_mm_mul_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_mul_sd_asym_max_min,
                "test_x86_sse2_mm_mul_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_mul_pd, "test_x86_sse2_mm_mul_pd"),
            (test_x86_sse2_mm_mul_pd_normal2, "test_x86_sse2_mm_mul_pd_normal2"),
            (test_x86_sse2_mm_mul_pd_normal3, "test_x86_sse2_mm_mul_pd_normal3"),
            (
                test_x86_sse2_mm_mul_pd_boundary_min,
                "test_x86_sse2_mm_mul_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_mul_pd_boundary_max,
                "test_x86_sse2_mm_mul_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_mul_pd_boundary_zero,
                "test_x86_sse2_mm_mul_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_mul_pd_boundary_allones,
                "test_x86_sse2_mm_mul_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_mul_pd_boundary_mixed,
                "test_x86_sse2_mm_mul_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_mul_pd_asym_min_max,
                "test_x86_sse2_mm_mul_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_mul_pd_asym_max_min,
                "test_x86_sse2_mm_mul_pd_asym_max_min",
            ),
            (test_x86_sse2_mm_sqrt_sd, "test_x86_sse2_mm_sqrt_sd"),
            (test_x86_sse2_mm_sqrt_sd_normal2, "test_x86_sse2_mm_sqrt_sd_normal2"),
            (test_x86_sse2_mm_sqrt_sd_normal3, "test_x86_sse2_mm_sqrt_sd_normal3"),
            (
                test_x86_sse2_mm_sqrt_sd_boundary_min,
                "test_x86_sse2_mm_sqrt_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_sqrt_sd_boundary_max,
                "test_x86_sse2_mm_sqrt_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_sqrt_sd_boundary_zero,
                "test_x86_sse2_mm_sqrt_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_sqrt_sd_boundary_allones,
                "test_x86_sse2_mm_sqrt_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_sqrt_sd_boundary_mixed,
                "test_x86_sse2_mm_sqrt_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_sqrt_sd_asym_min_max,
                "test_x86_sse2_mm_sqrt_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_sqrt_sd_asym_max_min,
                "test_x86_sse2_mm_sqrt_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_sqrt_pd, "test_x86_sse2_mm_sqrt_pd"),
            (test_x86_sse2_mm_sqrt_pd_normal2, "test_x86_sse2_mm_sqrt_pd_normal2"),
            (test_x86_sse2_mm_sqrt_pd_normal3, "test_x86_sse2_mm_sqrt_pd_normal3"),
            (
                test_x86_sse2_mm_sqrt_pd_boundary_min,
                "test_x86_sse2_mm_sqrt_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_sqrt_pd_boundary_max,
                "test_x86_sse2_mm_sqrt_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_sqrt_pd_boundary_zero,
                "test_x86_sse2_mm_sqrt_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_sqrt_pd_boundary_allones,
                "test_x86_sse2_mm_sqrt_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_sqrt_pd_boundary_mixed,
                "test_x86_sse2_mm_sqrt_pd_boundary_mixed",
            ),
            (test_x86_sse2_mm_sub_sd, "test_x86_sse2_mm_sub_sd"),
            (test_x86_sse2_mm_sub_sd_normal2, "test_x86_sse2_mm_sub_sd_normal2"),
            (test_x86_sse2_mm_sub_sd_normal3, "test_x86_sse2_mm_sub_sd_normal3"),
            (
                test_x86_sse2_mm_sub_sd_boundary_min,
                "test_x86_sse2_mm_sub_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_sub_sd_boundary_max,
                "test_x86_sse2_mm_sub_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_sub_sd_boundary_zero,
                "test_x86_sse2_mm_sub_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_sub_sd_boundary_allones,
                "test_x86_sse2_mm_sub_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_sub_sd_boundary_mixed,
                "test_x86_sse2_mm_sub_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_sub_sd_asym_min_max,
                "test_x86_sse2_mm_sub_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_sub_sd_asym_max_min,
                "test_x86_sse2_mm_sub_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_sub_pd, "test_x86_sse2_mm_sub_pd"),
            (test_x86_sse2_mm_sub_pd_normal2, "test_x86_sse2_mm_sub_pd_normal2"),
            (test_x86_sse2_mm_sub_pd_normal3, "test_x86_sse2_mm_sub_pd_normal3"),
            (
                test_x86_sse2_mm_sub_pd_boundary_min,
                "test_x86_sse2_mm_sub_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_sub_pd_boundary_max,
                "test_x86_sse2_mm_sub_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_sub_pd_boundary_zero,
                "test_x86_sse2_mm_sub_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_sub_pd_boundary_allones,
                "test_x86_sse2_mm_sub_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_sub_pd_boundary_mixed,
                "test_x86_sse2_mm_sub_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_sub_pd_asym_min_max,
                "test_x86_sse2_mm_sub_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_sub_pd_asym_max_min,
                "test_x86_sse2_mm_sub_pd_asym_max_min",
            ),
            (
                test_x86_sse2_mm_sub_pd_prop_self_zero,
                "test_x86_sse2_mm_sub_pd_prop_self_zero",
            ),
            (test_x86_sse2_mm_and_pd, "test_x86_sse2_mm_and_pd"),
            (test_x86_sse2_mm_and_pd_normal2, "test_x86_sse2_mm_and_pd_normal2"),
            (test_x86_sse2_mm_and_pd_normal3, "test_x86_sse2_mm_and_pd_normal3"),
            (
                test_x86_sse2_mm_and_pd_boundary_min,
                "test_x86_sse2_mm_and_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_and_pd_boundary_max,
                "test_x86_sse2_mm_and_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_and_pd_boundary_zero,
                "test_x86_sse2_mm_and_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_and_pd_boundary_allones,
                "test_x86_sse2_mm_and_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_and_pd_boundary_mixed,
                "test_x86_sse2_mm_and_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_and_pd_asym_min_max,
                "test_x86_sse2_mm_and_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_and_pd_asym_max_min,
                "test_x86_sse2_mm_and_pd_asym_max_min",
            ),
            (
                test_x86_sse2_mm_and_pd_prop_commutative,
                "test_x86_sse2_mm_and_pd_prop_commutative",
            ),
            (
                test_x86_sse2_mm_and_pd_prop_idempotent,
                "test_x86_sse2_mm_and_pd_prop_idempotent",
            ),
            (test_x86_sse2_mm_andnot_pd, "test_x86_sse2_mm_andnot_pd"),
            (test_x86_sse2_mm_andnot_pd_normal2, "test_x86_sse2_mm_andnot_pd_normal2"),
            (test_x86_sse2_mm_andnot_pd_normal3, "test_x86_sse2_mm_andnot_pd_normal3"),
            (
                test_x86_sse2_mm_andnot_pd_boundary_min,
                "test_x86_sse2_mm_andnot_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_andnot_pd_boundary_max,
                "test_x86_sse2_mm_andnot_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_andnot_pd_boundary_zero,
                "test_x86_sse2_mm_andnot_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_andnot_pd_boundary_allones,
                "test_x86_sse2_mm_andnot_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_andnot_pd_boundary_mixed,
                "test_x86_sse2_mm_andnot_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_andnot_pd_asym_min_max,
                "test_x86_sse2_mm_andnot_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_andnot_pd_asym_max_min,
                "test_x86_sse2_mm_andnot_pd_asym_max_min",
            ),
            (
                test_x86_sse2_mm_andnot_pd_prop_self_zero,
                "test_x86_sse2_mm_andnot_pd_prop_self_zero",
            ),
            (test_x86_sse2_mm_or_pd, "test_x86_sse2_mm_or_pd"),
            (test_x86_sse2_mm_or_pd_normal2, "test_x86_sse2_mm_or_pd_normal2"),
            (test_x86_sse2_mm_or_pd_normal3, "test_x86_sse2_mm_or_pd_normal3"),
            (
                test_x86_sse2_mm_or_pd_boundary_min,
                "test_x86_sse2_mm_or_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_or_pd_boundary_max,
                "test_x86_sse2_mm_or_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_or_pd_boundary_zero,
                "test_x86_sse2_mm_or_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_or_pd_boundary_allones,
                "test_x86_sse2_mm_or_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_or_pd_boundary_mixed,
                "test_x86_sse2_mm_or_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_or_pd_asym_min_max,
                "test_x86_sse2_mm_or_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_or_pd_asym_max_min,
                "test_x86_sse2_mm_or_pd_asym_max_min",
            ),
            (
                test_x86_sse2_mm_or_pd_prop_commutative,
                "test_x86_sse2_mm_or_pd_prop_commutative",
            ),
            (
                test_x86_sse2_mm_or_pd_prop_idempotent,
                "test_x86_sse2_mm_or_pd_prop_idempotent",
            ),
            (
                test_x86_sse2_mm_or_pd_prop_identity,
                "test_x86_sse2_mm_or_pd_prop_identity",
            ),
            (test_x86_sse2_mm_xor_pd, "test_x86_sse2_mm_xor_pd"),
            (test_x86_sse2_mm_xor_pd_normal2, "test_x86_sse2_mm_xor_pd_normal2"),
            (test_x86_sse2_mm_xor_pd_normal3, "test_x86_sse2_mm_xor_pd_normal3"),
            (
                test_x86_sse2_mm_xor_pd_boundary_min,
                "test_x86_sse2_mm_xor_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_xor_pd_boundary_max,
                "test_x86_sse2_mm_xor_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_xor_pd_boundary_zero,
                "test_x86_sse2_mm_xor_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_xor_pd_boundary_allones,
                "test_x86_sse2_mm_xor_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_xor_pd_boundary_mixed,
                "test_x86_sse2_mm_xor_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_xor_pd_asym_min_max,
                "test_x86_sse2_mm_xor_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_xor_pd_asym_max_min,
                "test_x86_sse2_mm_xor_pd_asym_max_min",
            ),
            (
                test_x86_sse2_mm_xor_pd_prop_commutative,
                "test_x86_sse2_mm_xor_pd_prop_commutative",
            ),
            (
                test_x86_sse2_mm_xor_pd_prop_self_zero,
                "test_x86_sse2_mm_xor_pd_prop_self_zero",
            ),
            (test_x86_sse2_mm_cmpeq_sd, "test_x86_sse2_mm_cmpeq_sd"),
            (test_x86_sse2_mm_cmpeq_sd_normal2, "test_x86_sse2_mm_cmpeq_sd_normal2"),
            (test_x86_sse2_mm_cmpeq_sd_normal3, "test_x86_sse2_mm_cmpeq_sd_normal3"),
            (
                test_x86_sse2_mm_cmpeq_sd_boundary_min,
                "test_x86_sse2_mm_cmpeq_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpeq_sd_boundary_max,
                "test_x86_sse2_mm_cmpeq_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpeq_sd_boundary_zero,
                "test_x86_sse2_mm_cmpeq_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpeq_sd_boundary_allones,
                "test_x86_sse2_mm_cmpeq_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpeq_sd_boundary_mixed,
                "test_x86_sse2_mm_cmpeq_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpeq_sd_asym_min_max,
                "test_x86_sse2_mm_cmpeq_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpeq_sd_asym_max_min,
                "test_x86_sse2_mm_cmpeq_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmplt_sd, "test_x86_sse2_mm_cmplt_sd"),
            (test_x86_sse2_mm_cmplt_sd_normal2, "test_x86_sse2_mm_cmplt_sd_normal2"),
            (test_x86_sse2_mm_cmplt_sd_normal3, "test_x86_sse2_mm_cmplt_sd_normal3"),
            (
                test_x86_sse2_mm_cmplt_sd_boundary_min,
                "test_x86_sse2_mm_cmplt_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmplt_sd_boundary_max,
                "test_x86_sse2_mm_cmplt_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmplt_sd_boundary_zero,
                "test_x86_sse2_mm_cmplt_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmplt_sd_boundary_allones,
                "test_x86_sse2_mm_cmplt_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmplt_sd_boundary_mixed,
                "test_x86_sse2_mm_cmplt_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmplt_sd_asym_min_max,
                "test_x86_sse2_mm_cmplt_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmplt_sd_asym_max_min,
                "test_x86_sse2_mm_cmplt_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmple_sd, "test_x86_sse2_mm_cmple_sd"),
            (test_x86_sse2_mm_cmple_sd_normal2, "test_x86_sse2_mm_cmple_sd_normal2"),
            (test_x86_sse2_mm_cmple_sd_normal3, "test_x86_sse2_mm_cmple_sd_normal3"),
            (
                test_x86_sse2_mm_cmple_sd_boundary_min,
                "test_x86_sse2_mm_cmple_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmple_sd_boundary_max,
                "test_x86_sse2_mm_cmple_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmple_sd_boundary_zero,
                "test_x86_sse2_mm_cmple_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmple_sd_boundary_allones,
                "test_x86_sse2_mm_cmple_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmple_sd_boundary_mixed,
                "test_x86_sse2_mm_cmple_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmple_sd_asym_min_max,
                "test_x86_sse2_mm_cmple_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmple_sd_asym_max_min,
                "test_x86_sse2_mm_cmple_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpgt_sd, "test_x86_sse2_mm_cmpgt_sd"),
            (test_x86_sse2_mm_cmpgt_sd_normal2, "test_x86_sse2_mm_cmpgt_sd_normal2"),
            (test_x86_sse2_mm_cmpgt_sd_normal3, "test_x86_sse2_mm_cmpgt_sd_normal3"),
            (
                test_x86_sse2_mm_cmpgt_sd_boundary_min,
                "test_x86_sse2_mm_cmpgt_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpgt_sd_boundary_max,
                "test_x86_sse2_mm_cmpgt_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpgt_sd_boundary_zero,
                "test_x86_sse2_mm_cmpgt_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpgt_sd_boundary_allones,
                "test_x86_sse2_mm_cmpgt_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpgt_sd_boundary_mixed,
                "test_x86_sse2_mm_cmpgt_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpgt_sd_asym_min_max,
                "test_x86_sse2_mm_cmpgt_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpgt_sd_asym_max_min,
                "test_x86_sse2_mm_cmpgt_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpge_sd, "test_x86_sse2_mm_cmpge_sd"),
            (test_x86_sse2_mm_cmpge_sd_normal2, "test_x86_sse2_mm_cmpge_sd_normal2"),
            (test_x86_sse2_mm_cmpge_sd_normal3, "test_x86_sse2_mm_cmpge_sd_normal3"),
            (
                test_x86_sse2_mm_cmpge_sd_boundary_min,
                "test_x86_sse2_mm_cmpge_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpge_sd_boundary_max,
                "test_x86_sse2_mm_cmpge_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpge_sd_boundary_zero,
                "test_x86_sse2_mm_cmpge_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpge_sd_boundary_allones,
                "test_x86_sse2_mm_cmpge_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpge_sd_boundary_mixed,
                "test_x86_sse2_mm_cmpge_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpge_sd_asym_min_max,
                "test_x86_sse2_mm_cmpge_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpge_sd_asym_max_min,
                "test_x86_sse2_mm_cmpge_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpord_sd, "test_x86_sse2_mm_cmpord_sd"),
            (test_x86_sse2_mm_cmpord_sd_normal2, "test_x86_sse2_mm_cmpord_sd_normal2"),
            (test_x86_sse2_mm_cmpord_sd_normal3, "test_x86_sse2_mm_cmpord_sd_normal3"),
            (
                test_x86_sse2_mm_cmpord_sd_boundary_min,
                "test_x86_sse2_mm_cmpord_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpord_sd_boundary_max,
                "test_x86_sse2_mm_cmpord_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpord_sd_boundary_zero,
                "test_x86_sse2_mm_cmpord_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpord_sd_boundary_allones,
                "test_x86_sse2_mm_cmpord_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpord_sd_boundary_mixed,
                "test_x86_sse2_mm_cmpord_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpord_sd_asym_min_max,
                "test_x86_sse2_mm_cmpord_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpord_sd_asym_max_min,
                "test_x86_sse2_mm_cmpord_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpunord_sd, "test_x86_sse2_mm_cmpunord_sd"),
            (
                test_x86_sse2_mm_cmpunord_sd_normal2,
                "test_x86_sse2_mm_cmpunord_sd_normal2",
            ),
            (
                test_x86_sse2_mm_cmpunord_sd_normal3,
                "test_x86_sse2_mm_cmpunord_sd_normal3",
            ),
            (
                test_x86_sse2_mm_cmpunord_sd_boundary_min,
                "test_x86_sse2_mm_cmpunord_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpunord_sd_boundary_max,
                "test_x86_sse2_mm_cmpunord_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpunord_sd_boundary_zero,
                "test_x86_sse2_mm_cmpunord_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpunord_sd_boundary_allones,
                "test_x86_sse2_mm_cmpunord_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpunord_sd_boundary_mixed,
                "test_x86_sse2_mm_cmpunord_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpunord_sd_asym_min_max,
                "test_x86_sse2_mm_cmpunord_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpunord_sd_asym_max_min,
                "test_x86_sse2_mm_cmpunord_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpneq_sd, "test_x86_sse2_mm_cmpneq_sd"),
            (test_x86_sse2_mm_cmpneq_sd_normal2, "test_x86_sse2_mm_cmpneq_sd_normal2"),
            (test_x86_sse2_mm_cmpneq_sd_normal3, "test_x86_sse2_mm_cmpneq_sd_normal3"),
            (
                test_x86_sse2_mm_cmpneq_sd_boundary_min,
                "test_x86_sse2_mm_cmpneq_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpneq_sd_boundary_max,
                "test_x86_sse2_mm_cmpneq_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpneq_sd_boundary_zero,
                "test_x86_sse2_mm_cmpneq_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpneq_sd_boundary_allones,
                "test_x86_sse2_mm_cmpneq_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpneq_sd_boundary_mixed,
                "test_x86_sse2_mm_cmpneq_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpneq_sd_asym_min_max,
                "test_x86_sse2_mm_cmpneq_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpneq_sd_asym_max_min,
                "test_x86_sse2_mm_cmpneq_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpnlt_sd, "test_x86_sse2_mm_cmpnlt_sd"),
            (test_x86_sse2_mm_cmpnlt_sd_normal2, "test_x86_sse2_mm_cmpnlt_sd_normal2"),
            (test_x86_sse2_mm_cmpnlt_sd_normal3, "test_x86_sse2_mm_cmpnlt_sd_normal3"),
            (
                test_x86_sse2_mm_cmpnlt_sd_boundary_min,
                "test_x86_sse2_mm_cmpnlt_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpnlt_sd_boundary_max,
                "test_x86_sse2_mm_cmpnlt_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpnlt_sd_boundary_zero,
                "test_x86_sse2_mm_cmpnlt_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpnlt_sd_boundary_allones,
                "test_x86_sse2_mm_cmpnlt_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpnlt_sd_boundary_mixed,
                "test_x86_sse2_mm_cmpnlt_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpnlt_sd_asym_min_max,
                "test_x86_sse2_mm_cmpnlt_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpnlt_sd_asym_max_min,
                "test_x86_sse2_mm_cmpnlt_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpnle_sd, "test_x86_sse2_mm_cmpnle_sd"),
            (test_x86_sse2_mm_cmpnle_sd_normal2, "test_x86_sse2_mm_cmpnle_sd_normal2"),
            (test_x86_sse2_mm_cmpnle_sd_normal3, "test_x86_sse2_mm_cmpnle_sd_normal3"),
            (
                test_x86_sse2_mm_cmpnle_sd_boundary_min,
                "test_x86_sse2_mm_cmpnle_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpnle_sd_boundary_max,
                "test_x86_sse2_mm_cmpnle_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpnle_sd_boundary_zero,
                "test_x86_sse2_mm_cmpnle_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpnle_sd_boundary_allones,
                "test_x86_sse2_mm_cmpnle_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpnle_sd_boundary_mixed,
                "test_x86_sse2_mm_cmpnle_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpnle_sd_asym_min_max,
                "test_x86_sse2_mm_cmpnle_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpnle_sd_asym_max_min,
                "test_x86_sse2_mm_cmpnle_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpngt_sd, "test_x86_sse2_mm_cmpngt_sd"),
            (test_x86_sse2_mm_cmpngt_sd_normal2, "test_x86_sse2_mm_cmpngt_sd_normal2"),
            (test_x86_sse2_mm_cmpngt_sd_normal3, "test_x86_sse2_mm_cmpngt_sd_normal3"),
            (
                test_x86_sse2_mm_cmpngt_sd_boundary_min,
                "test_x86_sse2_mm_cmpngt_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpngt_sd_boundary_max,
                "test_x86_sse2_mm_cmpngt_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpngt_sd_boundary_zero,
                "test_x86_sse2_mm_cmpngt_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpngt_sd_boundary_allones,
                "test_x86_sse2_mm_cmpngt_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpngt_sd_boundary_mixed,
                "test_x86_sse2_mm_cmpngt_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpngt_sd_asym_min_max,
                "test_x86_sse2_mm_cmpngt_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpngt_sd_asym_max_min,
                "test_x86_sse2_mm_cmpngt_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpnge_sd, "test_x86_sse2_mm_cmpnge_sd"),
            (test_x86_sse2_mm_cmpnge_sd_normal2, "test_x86_sse2_mm_cmpnge_sd_normal2"),
            (test_x86_sse2_mm_cmpnge_sd_normal3, "test_x86_sse2_mm_cmpnge_sd_normal3"),
            (
                test_x86_sse2_mm_cmpnge_sd_boundary_min,
                "test_x86_sse2_mm_cmpnge_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpnge_sd_boundary_max,
                "test_x86_sse2_mm_cmpnge_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpnge_sd_boundary_zero,
                "test_x86_sse2_mm_cmpnge_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpnge_sd_boundary_allones,
                "test_x86_sse2_mm_cmpnge_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpnge_sd_boundary_mixed,
                "test_x86_sse2_mm_cmpnge_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpnge_sd_asym_min_max,
                "test_x86_sse2_mm_cmpnge_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpnge_sd_asym_max_min,
                "test_x86_sse2_mm_cmpnge_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpeq_pd, "test_x86_sse2_mm_cmpeq_pd"),
            (test_x86_sse2_mm_cmpeq_pd_normal2, "test_x86_sse2_mm_cmpeq_pd_normal2"),
            (test_x86_sse2_mm_cmpeq_pd_normal3, "test_x86_sse2_mm_cmpeq_pd_normal3"),
            (
                test_x86_sse2_mm_cmpeq_pd_boundary_min,
                "test_x86_sse2_mm_cmpeq_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpeq_pd_boundary_max,
                "test_x86_sse2_mm_cmpeq_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpeq_pd_boundary_zero,
                "test_x86_sse2_mm_cmpeq_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpeq_pd_boundary_allones,
                "test_x86_sse2_mm_cmpeq_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpeq_pd_boundary_mixed,
                "test_x86_sse2_mm_cmpeq_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpeq_pd_asym_min_max,
                "test_x86_sse2_mm_cmpeq_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpeq_pd_asym_max_min,
                "test_x86_sse2_mm_cmpeq_pd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmplt_pd, "test_x86_sse2_mm_cmplt_pd"),
            (test_x86_sse2_mm_cmplt_pd_normal2, "test_x86_sse2_mm_cmplt_pd_normal2"),
            (test_x86_sse2_mm_cmplt_pd_normal3, "test_x86_sse2_mm_cmplt_pd_normal3"),
            (
                test_x86_sse2_mm_cmplt_pd_boundary_min,
                "test_x86_sse2_mm_cmplt_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmplt_pd_boundary_max,
                "test_x86_sse2_mm_cmplt_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmplt_pd_boundary_zero,
                "test_x86_sse2_mm_cmplt_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmplt_pd_boundary_allones,
                "test_x86_sse2_mm_cmplt_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmplt_pd_boundary_mixed,
                "test_x86_sse2_mm_cmplt_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmplt_pd_asym_min_max,
                "test_x86_sse2_mm_cmplt_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmplt_pd_asym_max_min,
                "test_x86_sse2_mm_cmplt_pd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmple_pd, "test_x86_sse2_mm_cmple_pd"),
            (test_x86_sse2_mm_cmple_pd_normal2, "test_x86_sse2_mm_cmple_pd_normal2"),
            (test_x86_sse2_mm_cmple_pd_normal3, "test_x86_sse2_mm_cmple_pd_normal3"),
            (
                test_x86_sse2_mm_cmple_pd_boundary_min,
                "test_x86_sse2_mm_cmple_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmple_pd_boundary_max,
                "test_x86_sse2_mm_cmple_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmple_pd_boundary_zero,
                "test_x86_sse2_mm_cmple_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmple_pd_boundary_allones,
                "test_x86_sse2_mm_cmple_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmple_pd_boundary_mixed,
                "test_x86_sse2_mm_cmple_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmple_pd_asym_min_max,
                "test_x86_sse2_mm_cmple_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmple_pd_asym_max_min,
                "test_x86_sse2_mm_cmple_pd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpgt_pd, "test_x86_sse2_mm_cmpgt_pd"),
            (test_x86_sse2_mm_cmpgt_pd_normal2, "test_x86_sse2_mm_cmpgt_pd_normal2"),
            (test_x86_sse2_mm_cmpgt_pd_normal3, "test_x86_sse2_mm_cmpgt_pd_normal3"),
            (
                test_x86_sse2_mm_cmpgt_pd_boundary_min,
                "test_x86_sse2_mm_cmpgt_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpgt_pd_boundary_max,
                "test_x86_sse2_mm_cmpgt_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpgt_pd_boundary_zero,
                "test_x86_sse2_mm_cmpgt_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpgt_pd_boundary_allones,
                "test_x86_sse2_mm_cmpgt_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpgt_pd_boundary_mixed,
                "test_x86_sse2_mm_cmpgt_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpgt_pd_asym_min_max,
                "test_x86_sse2_mm_cmpgt_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpgt_pd_asym_max_min,
                "test_x86_sse2_mm_cmpgt_pd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpge_pd, "test_x86_sse2_mm_cmpge_pd"),
            (test_x86_sse2_mm_cmpge_pd_normal2, "test_x86_sse2_mm_cmpge_pd_normal2"),
            (test_x86_sse2_mm_cmpge_pd_normal3, "test_x86_sse2_mm_cmpge_pd_normal3"),
            (
                test_x86_sse2_mm_cmpge_pd_boundary_min,
                "test_x86_sse2_mm_cmpge_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpge_pd_boundary_max,
                "test_x86_sse2_mm_cmpge_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpge_pd_boundary_zero,
                "test_x86_sse2_mm_cmpge_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpge_pd_boundary_allones,
                "test_x86_sse2_mm_cmpge_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpge_pd_boundary_mixed,
                "test_x86_sse2_mm_cmpge_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpge_pd_asym_min_max,
                "test_x86_sse2_mm_cmpge_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpge_pd_asym_max_min,
                "test_x86_sse2_mm_cmpge_pd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpord_pd, "test_x86_sse2_mm_cmpord_pd"),
            (test_x86_sse2_mm_cmpord_pd_normal2, "test_x86_sse2_mm_cmpord_pd_normal2"),
            (test_x86_sse2_mm_cmpord_pd_normal3, "test_x86_sse2_mm_cmpord_pd_normal3"),
            (
                test_x86_sse2_mm_cmpord_pd_boundary_min,
                "test_x86_sse2_mm_cmpord_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpord_pd_boundary_max,
                "test_x86_sse2_mm_cmpord_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpord_pd_boundary_zero,
                "test_x86_sse2_mm_cmpord_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpord_pd_boundary_allones,
                "test_x86_sse2_mm_cmpord_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpord_pd_boundary_mixed,
                "test_x86_sse2_mm_cmpord_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpord_pd_asym_min_max,
                "test_x86_sse2_mm_cmpord_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpord_pd_asym_max_min,
                "test_x86_sse2_mm_cmpord_pd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpunord_pd, "test_x86_sse2_mm_cmpunord_pd"),
            (
                test_x86_sse2_mm_cmpunord_pd_normal2,
                "test_x86_sse2_mm_cmpunord_pd_normal2",
            ),
            (
                test_x86_sse2_mm_cmpunord_pd_normal3,
                "test_x86_sse2_mm_cmpunord_pd_normal3",
            ),
            (
                test_x86_sse2_mm_cmpunord_pd_boundary_min,
                "test_x86_sse2_mm_cmpunord_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpunord_pd_boundary_max,
                "test_x86_sse2_mm_cmpunord_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpunord_pd_boundary_zero,
                "test_x86_sse2_mm_cmpunord_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpunord_pd_boundary_allones,
                "test_x86_sse2_mm_cmpunord_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpunord_pd_boundary_mixed,
                "test_x86_sse2_mm_cmpunord_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpunord_pd_asym_min_max,
                "test_x86_sse2_mm_cmpunord_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpunord_pd_asym_max_min,
                "test_x86_sse2_mm_cmpunord_pd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpneq_pd, "test_x86_sse2_mm_cmpneq_pd"),
            (test_x86_sse2_mm_cmpneq_pd_normal2, "test_x86_sse2_mm_cmpneq_pd_normal2"),
            (test_x86_sse2_mm_cmpneq_pd_normal3, "test_x86_sse2_mm_cmpneq_pd_normal3"),
            (
                test_x86_sse2_mm_cmpneq_pd_boundary_min,
                "test_x86_sse2_mm_cmpneq_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpneq_pd_boundary_max,
                "test_x86_sse2_mm_cmpneq_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpneq_pd_boundary_zero,
                "test_x86_sse2_mm_cmpneq_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpneq_pd_boundary_allones,
                "test_x86_sse2_mm_cmpneq_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpneq_pd_boundary_mixed,
                "test_x86_sse2_mm_cmpneq_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpneq_pd_asym_min_max,
                "test_x86_sse2_mm_cmpneq_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpneq_pd_asym_max_min,
                "test_x86_sse2_mm_cmpneq_pd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpnlt_pd, "test_x86_sse2_mm_cmpnlt_pd"),
            (test_x86_sse2_mm_cmpnlt_pd_normal2, "test_x86_sse2_mm_cmpnlt_pd_normal2"),
            (test_x86_sse2_mm_cmpnlt_pd_normal3, "test_x86_sse2_mm_cmpnlt_pd_normal3"),
            (
                test_x86_sse2_mm_cmpnlt_pd_boundary_min,
                "test_x86_sse2_mm_cmpnlt_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpnlt_pd_boundary_max,
                "test_x86_sse2_mm_cmpnlt_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpnlt_pd_boundary_zero,
                "test_x86_sse2_mm_cmpnlt_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpnlt_pd_boundary_allones,
                "test_x86_sse2_mm_cmpnlt_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpnlt_pd_boundary_mixed,
                "test_x86_sse2_mm_cmpnlt_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpnlt_pd_asym_min_max,
                "test_x86_sse2_mm_cmpnlt_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpnlt_pd_asym_max_min,
                "test_x86_sse2_mm_cmpnlt_pd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpnle_pd, "test_x86_sse2_mm_cmpnle_pd"),
            (test_x86_sse2_mm_cmpnle_pd_normal2, "test_x86_sse2_mm_cmpnle_pd_normal2"),
            (test_x86_sse2_mm_cmpnle_pd_normal3, "test_x86_sse2_mm_cmpnle_pd_normal3"),
            (
                test_x86_sse2_mm_cmpnle_pd_boundary_min,
                "test_x86_sse2_mm_cmpnle_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpnle_pd_boundary_max,
                "test_x86_sse2_mm_cmpnle_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpnle_pd_boundary_zero,
                "test_x86_sse2_mm_cmpnle_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpnle_pd_boundary_allones,
                "test_x86_sse2_mm_cmpnle_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpnle_pd_boundary_mixed,
                "test_x86_sse2_mm_cmpnle_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpnle_pd_asym_min_max,
                "test_x86_sse2_mm_cmpnle_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpnle_pd_asym_max_min,
                "test_x86_sse2_mm_cmpnle_pd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpngt_pd, "test_x86_sse2_mm_cmpngt_pd"),
            (test_x86_sse2_mm_cmpngt_pd_normal2, "test_x86_sse2_mm_cmpngt_pd_normal2"),
            (test_x86_sse2_mm_cmpngt_pd_normal3, "test_x86_sse2_mm_cmpngt_pd_normal3"),
            (
                test_x86_sse2_mm_cmpngt_pd_boundary_min,
                "test_x86_sse2_mm_cmpngt_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpngt_pd_boundary_max,
                "test_x86_sse2_mm_cmpngt_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpngt_pd_boundary_zero,
                "test_x86_sse2_mm_cmpngt_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpngt_pd_boundary_allones,
                "test_x86_sse2_mm_cmpngt_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpngt_pd_boundary_mixed,
                "test_x86_sse2_mm_cmpngt_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpngt_pd_asym_min_max,
                "test_x86_sse2_mm_cmpngt_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpngt_pd_asym_max_min,
                "test_x86_sse2_mm_cmpngt_pd_asym_max_min",
            ),
            (test_x86_sse2_mm_cmpnge_pd, "test_x86_sse2_mm_cmpnge_pd"),
            (test_x86_sse2_mm_cmpnge_pd_normal2, "test_x86_sse2_mm_cmpnge_pd_normal2"),
            (test_x86_sse2_mm_cmpnge_pd_normal3, "test_x86_sse2_mm_cmpnge_pd_normal3"),
            (
                test_x86_sse2_mm_cmpnge_pd_boundary_min,
                "test_x86_sse2_mm_cmpnge_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cmpnge_pd_boundary_max,
                "test_x86_sse2_mm_cmpnge_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cmpnge_pd_boundary_zero,
                "test_x86_sse2_mm_cmpnge_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cmpnge_pd_boundary_allones,
                "test_x86_sse2_mm_cmpnge_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cmpnge_pd_boundary_mixed,
                "test_x86_sse2_mm_cmpnge_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_cmpnge_pd_asym_min_max,
                "test_x86_sse2_mm_cmpnge_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_cmpnge_pd_asym_max_min,
                "test_x86_sse2_mm_cmpnge_pd_asym_max_min",
            ),
            (test_x86_sse2_mm_comieq_sd, "test_x86_sse2_mm_comieq_sd"),
            (test_x86_sse2_mm_comieq_sd_normal2, "test_x86_sse2_mm_comieq_sd_normal2"),
            (test_x86_sse2_mm_comieq_sd_normal3, "test_x86_sse2_mm_comieq_sd_normal3"),
            (
                test_x86_sse2_mm_comieq_sd_boundary_min,
                "test_x86_sse2_mm_comieq_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_comieq_sd_boundary_max,
                "test_x86_sse2_mm_comieq_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_comieq_sd_boundary_zero,
                "test_x86_sse2_mm_comieq_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_comieq_sd_boundary_allones,
                "test_x86_sse2_mm_comieq_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_comieq_sd_boundary_mixed,
                "test_x86_sse2_mm_comieq_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_comieq_sd_asym_min_max,
                "test_x86_sse2_mm_comieq_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_comieq_sd_asym_max_min,
                "test_x86_sse2_mm_comieq_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_comilt_sd, "test_x86_sse2_mm_comilt_sd"),
            (test_x86_sse2_mm_comilt_sd_normal2, "test_x86_sse2_mm_comilt_sd_normal2"),
            (test_x86_sse2_mm_comilt_sd_normal3, "test_x86_sse2_mm_comilt_sd_normal3"),
            (
                test_x86_sse2_mm_comilt_sd_boundary_min,
                "test_x86_sse2_mm_comilt_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_comilt_sd_boundary_max,
                "test_x86_sse2_mm_comilt_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_comilt_sd_boundary_zero,
                "test_x86_sse2_mm_comilt_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_comilt_sd_boundary_allones,
                "test_x86_sse2_mm_comilt_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_comilt_sd_boundary_mixed,
                "test_x86_sse2_mm_comilt_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_comilt_sd_asym_min_max,
                "test_x86_sse2_mm_comilt_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_comilt_sd_asym_max_min,
                "test_x86_sse2_mm_comilt_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_comile_sd, "test_x86_sse2_mm_comile_sd"),
            (test_x86_sse2_mm_comile_sd_normal2, "test_x86_sse2_mm_comile_sd_normal2"),
            (test_x86_sse2_mm_comile_sd_normal3, "test_x86_sse2_mm_comile_sd_normal3"),
            (
                test_x86_sse2_mm_comile_sd_boundary_min,
                "test_x86_sse2_mm_comile_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_comile_sd_boundary_max,
                "test_x86_sse2_mm_comile_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_comile_sd_boundary_zero,
                "test_x86_sse2_mm_comile_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_comile_sd_boundary_allones,
                "test_x86_sse2_mm_comile_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_comile_sd_boundary_mixed,
                "test_x86_sse2_mm_comile_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_comile_sd_asym_min_max,
                "test_x86_sse2_mm_comile_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_comile_sd_asym_max_min,
                "test_x86_sse2_mm_comile_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_comigt_sd, "test_x86_sse2_mm_comigt_sd"),
            (test_x86_sse2_mm_comigt_sd_normal2, "test_x86_sse2_mm_comigt_sd_normal2"),
            (test_x86_sse2_mm_comigt_sd_normal3, "test_x86_sse2_mm_comigt_sd_normal3"),
            (
                test_x86_sse2_mm_comigt_sd_boundary_min,
                "test_x86_sse2_mm_comigt_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_comigt_sd_boundary_max,
                "test_x86_sse2_mm_comigt_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_comigt_sd_boundary_zero,
                "test_x86_sse2_mm_comigt_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_comigt_sd_boundary_allones,
                "test_x86_sse2_mm_comigt_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_comigt_sd_boundary_mixed,
                "test_x86_sse2_mm_comigt_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_comigt_sd_asym_min_max,
                "test_x86_sse2_mm_comigt_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_comigt_sd_asym_max_min,
                "test_x86_sse2_mm_comigt_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_comige_sd, "test_x86_sse2_mm_comige_sd"),
            (test_x86_sse2_mm_comige_sd_normal2, "test_x86_sse2_mm_comige_sd_normal2"),
            (test_x86_sse2_mm_comige_sd_normal3, "test_x86_sse2_mm_comige_sd_normal3"),
            (
                test_x86_sse2_mm_comige_sd_boundary_min,
                "test_x86_sse2_mm_comige_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_comige_sd_boundary_max,
                "test_x86_sse2_mm_comige_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_comige_sd_boundary_zero,
                "test_x86_sse2_mm_comige_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_comige_sd_boundary_allones,
                "test_x86_sse2_mm_comige_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_comige_sd_boundary_mixed,
                "test_x86_sse2_mm_comige_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_comige_sd_asym_min_max,
                "test_x86_sse2_mm_comige_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_comige_sd_asym_max_min,
                "test_x86_sse2_mm_comige_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_comineq_sd, "test_x86_sse2_mm_comineq_sd"),
            (
                test_x86_sse2_mm_comineq_sd_normal2,
                "test_x86_sse2_mm_comineq_sd_normal2",
            ),
            (
                test_x86_sse2_mm_comineq_sd_normal3,
                "test_x86_sse2_mm_comineq_sd_normal3",
            ),
            (
                test_x86_sse2_mm_comineq_sd_boundary_min,
                "test_x86_sse2_mm_comineq_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_comineq_sd_boundary_max,
                "test_x86_sse2_mm_comineq_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_comineq_sd_boundary_zero,
                "test_x86_sse2_mm_comineq_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_comineq_sd_boundary_allones,
                "test_x86_sse2_mm_comineq_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_comineq_sd_boundary_mixed,
                "test_x86_sse2_mm_comineq_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_comineq_sd_asym_min_max,
                "test_x86_sse2_mm_comineq_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_comineq_sd_asym_max_min,
                "test_x86_sse2_mm_comineq_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_ucomieq_sd, "test_x86_sse2_mm_ucomieq_sd"),
            (
                test_x86_sse2_mm_ucomieq_sd_normal2,
                "test_x86_sse2_mm_ucomieq_sd_normal2",
            ),
            (
                test_x86_sse2_mm_ucomieq_sd_normal3,
                "test_x86_sse2_mm_ucomieq_sd_normal3",
            ),
            (
                test_x86_sse2_mm_ucomieq_sd_boundary_min,
                "test_x86_sse2_mm_ucomieq_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_ucomieq_sd_boundary_max,
                "test_x86_sse2_mm_ucomieq_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_ucomieq_sd_boundary_zero,
                "test_x86_sse2_mm_ucomieq_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_ucomieq_sd_boundary_allones,
                "test_x86_sse2_mm_ucomieq_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_ucomieq_sd_boundary_mixed,
                "test_x86_sse2_mm_ucomieq_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_ucomieq_sd_asym_min_max,
                "test_x86_sse2_mm_ucomieq_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_ucomieq_sd_asym_max_min,
                "test_x86_sse2_mm_ucomieq_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_ucomilt_sd, "test_x86_sse2_mm_ucomilt_sd"),
            (
                test_x86_sse2_mm_ucomilt_sd_normal2,
                "test_x86_sse2_mm_ucomilt_sd_normal2",
            ),
            (
                test_x86_sse2_mm_ucomilt_sd_normal3,
                "test_x86_sse2_mm_ucomilt_sd_normal3",
            ),
            (
                test_x86_sse2_mm_ucomilt_sd_boundary_min,
                "test_x86_sse2_mm_ucomilt_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_ucomilt_sd_boundary_max,
                "test_x86_sse2_mm_ucomilt_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_ucomilt_sd_boundary_zero,
                "test_x86_sse2_mm_ucomilt_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_ucomilt_sd_boundary_allones,
                "test_x86_sse2_mm_ucomilt_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_ucomilt_sd_boundary_mixed,
                "test_x86_sse2_mm_ucomilt_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_ucomilt_sd_asym_min_max,
                "test_x86_sse2_mm_ucomilt_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_ucomilt_sd_asym_max_min,
                "test_x86_sse2_mm_ucomilt_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_ucomile_sd, "test_x86_sse2_mm_ucomile_sd"),
            (
                test_x86_sse2_mm_ucomile_sd_normal2,
                "test_x86_sse2_mm_ucomile_sd_normal2",
            ),
            (
                test_x86_sse2_mm_ucomile_sd_normal3,
                "test_x86_sse2_mm_ucomile_sd_normal3",
            ),
            (
                test_x86_sse2_mm_ucomile_sd_boundary_min,
                "test_x86_sse2_mm_ucomile_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_ucomile_sd_boundary_max,
                "test_x86_sse2_mm_ucomile_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_ucomile_sd_boundary_zero,
                "test_x86_sse2_mm_ucomile_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_ucomile_sd_boundary_allones,
                "test_x86_sse2_mm_ucomile_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_ucomile_sd_boundary_mixed,
                "test_x86_sse2_mm_ucomile_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_ucomile_sd_asym_min_max,
                "test_x86_sse2_mm_ucomile_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_ucomile_sd_asym_max_min,
                "test_x86_sse2_mm_ucomile_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_ucomigt_sd, "test_x86_sse2_mm_ucomigt_sd"),
            (
                test_x86_sse2_mm_ucomigt_sd_normal2,
                "test_x86_sse2_mm_ucomigt_sd_normal2",
            ),
            (
                test_x86_sse2_mm_ucomigt_sd_normal3,
                "test_x86_sse2_mm_ucomigt_sd_normal3",
            ),
            (
                test_x86_sse2_mm_ucomigt_sd_boundary_min,
                "test_x86_sse2_mm_ucomigt_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_ucomigt_sd_boundary_max,
                "test_x86_sse2_mm_ucomigt_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_ucomigt_sd_boundary_zero,
                "test_x86_sse2_mm_ucomigt_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_ucomigt_sd_boundary_allones,
                "test_x86_sse2_mm_ucomigt_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_ucomigt_sd_boundary_mixed,
                "test_x86_sse2_mm_ucomigt_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_ucomigt_sd_asym_min_max,
                "test_x86_sse2_mm_ucomigt_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_ucomigt_sd_asym_max_min,
                "test_x86_sse2_mm_ucomigt_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_ucomige_sd, "test_x86_sse2_mm_ucomige_sd"),
            (
                test_x86_sse2_mm_ucomige_sd_normal2,
                "test_x86_sse2_mm_ucomige_sd_normal2",
            ),
            (
                test_x86_sse2_mm_ucomige_sd_normal3,
                "test_x86_sse2_mm_ucomige_sd_normal3",
            ),
            (
                test_x86_sse2_mm_ucomige_sd_boundary_min,
                "test_x86_sse2_mm_ucomige_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_ucomige_sd_boundary_max,
                "test_x86_sse2_mm_ucomige_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_ucomige_sd_boundary_zero,
                "test_x86_sse2_mm_ucomige_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_ucomige_sd_boundary_allones,
                "test_x86_sse2_mm_ucomige_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_ucomige_sd_boundary_mixed,
                "test_x86_sse2_mm_ucomige_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_ucomige_sd_asym_min_max,
                "test_x86_sse2_mm_ucomige_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_ucomige_sd_asym_max_min,
                "test_x86_sse2_mm_ucomige_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_ucomineq_sd, "test_x86_sse2_mm_ucomineq_sd"),
            (
                test_x86_sse2_mm_ucomineq_sd_normal2,
                "test_x86_sse2_mm_ucomineq_sd_normal2",
            ),
            (
                test_x86_sse2_mm_ucomineq_sd_normal3,
                "test_x86_sse2_mm_ucomineq_sd_normal3",
            ),
            (
                test_x86_sse2_mm_ucomineq_sd_boundary_min,
                "test_x86_sse2_mm_ucomineq_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_ucomineq_sd_boundary_max,
                "test_x86_sse2_mm_ucomineq_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_ucomineq_sd_boundary_zero,
                "test_x86_sse2_mm_ucomineq_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_ucomineq_sd_boundary_allones,
                "test_x86_sse2_mm_ucomineq_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_ucomineq_sd_boundary_mixed,
                "test_x86_sse2_mm_ucomineq_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_ucomineq_sd_asym_min_max,
                "test_x86_sse2_mm_ucomineq_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_ucomineq_sd_asym_max_min,
                "test_x86_sse2_mm_ucomineq_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_cvtpd_ps, "test_x86_sse2_mm_cvtpd_ps"),
            (test_x86_sse2_mm_cvtps_pd, "test_x86_sse2_mm_cvtps_pd"),
            (test_x86_sse2_mm_cvtpd_epi32, "test_x86_sse2_mm_cvtpd_epi32"),
            (test_x86_sse2_mm_cvtsd_si32, "test_x86_sse2_mm_cvtsd_si32"),
            (
                test_x86_sse2_mm_cvtsd_si32_normal2,
                "test_x86_sse2_mm_cvtsd_si32_normal2",
            ),
            (
                test_x86_sse2_mm_cvtsd_si32_normal3,
                "test_x86_sse2_mm_cvtsd_si32_normal3",
            ),
            (
                test_x86_sse2_mm_cvtsd_si32_boundary_min,
                "test_x86_sse2_mm_cvtsd_si32_boundary_min",
            ),
            (
                test_x86_sse2_mm_cvtsd_si32_boundary_max,
                "test_x86_sse2_mm_cvtsd_si32_boundary_max",
            ),
            (
                test_x86_sse2_mm_cvtsd_si32_boundary_zero,
                "test_x86_sse2_mm_cvtsd_si32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cvtsd_si32_boundary_allones,
                "test_x86_sse2_mm_cvtsd_si32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cvtsd_si32_boundary_mixed,
                "test_x86_sse2_mm_cvtsd_si32_boundary_mixed",
            ),
            (test_x86_sse2_mm_cvtsd_ss, "test_x86_sse2_mm_cvtsd_ss"),
            (test_x86_sse2_mm_cvtsd_ss_normal2, "test_x86_sse2_mm_cvtsd_ss_normal2"),
            (test_x86_sse2_mm_cvtsd_ss_normal3, "test_x86_sse2_mm_cvtsd_ss_normal3"),
            (
                test_x86_sse2_mm_cvtsd_ss_boundary_min,
                "test_x86_sse2_mm_cvtsd_ss_boundary_min",
            ),
            (
                test_x86_sse2_mm_cvtsd_ss_boundary_max,
                "test_x86_sse2_mm_cvtsd_ss_boundary_max",
            ),
            (
                test_x86_sse2_mm_cvtsd_ss_boundary_zero,
                "test_x86_sse2_mm_cvtsd_ss_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cvtsd_ss_boundary_allones,
                "test_x86_sse2_mm_cvtsd_ss_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cvtsd_ss_boundary_mixed,
                "test_x86_sse2_mm_cvtsd_ss_boundary_mixed",
            ),
            (test_x86_sse2_mm_cvtsd_f64, "test_x86_sse2_mm_cvtsd_f64"),
            (test_x86_sse2_mm_cvtsd_f64_normal2, "test_x86_sse2_mm_cvtsd_f64_normal2"),
            (test_x86_sse2_mm_cvtsd_f64_normal3, "test_x86_sse2_mm_cvtsd_f64_normal3"),
            (
                test_x86_sse2_mm_cvtsd_f64_boundary_min,
                "test_x86_sse2_mm_cvtsd_f64_boundary_min",
            ),
            (
                test_x86_sse2_mm_cvtsd_f64_boundary_max,
                "test_x86_sse2_mm_cvtsd_f64_boundary_max",
            ),
            (
                test_x86_sse2_mm_cvtsd_f64_boundary_zero,
                "test_x86_sse2_mm_cvtsd_f64_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cvtsd_f64_boundary_allones,
                "test_x86_sse2_mm_cvtsd_f64_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cvtsd_f64_boundary_mixed,
                "test_x86_sse2_mm_cvtsd_f64_boundary_mixed",
            ),
            (test_x86_sse2_mm_cvtss_sd, "test_x86_sse2_mm_cvtss_sd"),
            (test_x86_sse2_mm_cvtss_sd_normal2, "test_x86_sse2_mm_cvtss_sd_normal2"),
            (test_x86_sse2_mm_cvtss_sd_normal3, "test_x86_sse2_mm_cvtss_sd_normal3"),
            (
                test_x86_sse2_mm_cvtss_sd_boundary_min,
                "test_x86_sse2_mm_cvtss_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_cvtss_sd_boundary_max,
                "test_x86_sse2_mm_cvtss_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_cvtss_sd_boundary_zero,
                "test_x86_sse2_mm_cvtss_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cvtss_sd_boundary_allones,
                "test_x86_sse2_mm_cvtss_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cvtss_sd_boundary_mixed,
                "test_x86_sse2_mm_cvtss_sd_boundary_mixed",
            ),
            (test_x86_sse2_mm_cvttpd_epi32, "test_x86_sse2_mm_cvttpd_epi32"),
            (test_x86_sse2_mm_cvttsd_si32, "test_x86_sse2_mm_cvttsd_si32"),
            (
                test_x86_sse2_mm_cvttsd_si32_normal2,
                "test_x86_sse2_mm_cvttsd_si32_normal2",
            ),
            (
                test_x86_sse2_mm_cvttsd_si32_normal3,
                "test_x86_sse2_mm_cvttsd_si32_normal3",
            ),
            (
                test_x86_sse2_mm_cvttsd_si32_boundary_min,
                "test_x86_sse2_mm_cvttsd_si32_boundary_min",
            ),
            (
                test_x86_sse2_mm_cvttsd_si32_boundary_max,
                "test_x86_sse2_mm_cvttsd_si32_boundary_max",
            ),
            (
                test_x86_sse2_mm_cvttsd_si32_boundary_zero,
                "test_x86_sse2_mm_cvttsd_si32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_cvttsd_si32_boundary_allones,
                "test_x86_sse2_mm_cvttsd_si32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_cvttsd_si32_boundary_mixed,
                "test_x86_sse2_mm_cvttsd_si32_boundary_mixed",
            ),
            (test_x86_sse2_mm_cvttps_epi32, "test_x86_sse2_mm_cvttps_epi32"),
            (test_x86_sse2_mm_set_sd, "test_x86_sse2_mm_set_sd"),
            (test_x86_sse2_mm_set1_pd, "test_x86_sse2_mm_set1_pd"),
            (test_x86_sse2_mm_set_pd1, "test_x86_sse2_mm_set_pd1"),
            (test_x86_sse2_mm_set_pd, "test_x86_sse2_mm_set_pd"),
            (test_x86_sse2_mm_setr_pd, "test_x86_sse2_mm_setr_pd"),
            (test_x86_sse2_mm_setzero_pd, "test_x86_sse2_mm_setzero_pd"),
            (test_x86_sse2_mm_movemask_pd, "test_x86_sse2_mm_movemask_pd"),
            (
                test_x86_sse2_mm_movemask_pd_normal2,
                "test_x86_sse2_mm_movemask_pd_normal2",
            ),
            (
                test_x86_sse2_mm_movemask_pd_normal3,
                "test_x86_sse2_mm_movemask_pd_normal3",
            ),
            (
                test_x86_sse2_mm_movemask_pd_boundary_min,
                "test_x86_sse2_mm_movemask_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_movemask_pd_boundary_max,
                "test_x86_sse2_mm_movemask_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_movemask_pd_boundary_zero,
                "test_x86_sse2_mm_movemask_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_movemask_pd_boundary_allones,
                "test_x86_sse2_mm_movemask_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_movemask_pd_boundary_mixed,
                "test_x86_sse2_mm_movemask_pd_boundary_mixed",
            ),
            (test_x86_sse2_mm_load_pd, "test_x86_sse2_mm_load_pd"),
            (test_x86_sse2_mm_load_sd, "test_x86_sse2_mm_load_sd"),
            (test_x86_sse2_mm_loadh_pd, "test_x86_sse2_mm_loadh_pd"),
            (test_x86_sse2_mm_loadh_pd_normal2, "test_x86_sse2_mm_loadh_pd_normal2"),
            (test_x86_sse2_mm_loadh_pd_normal3, "test_x86_sse2_mm_loadh_pd_normal3"),
            (
                test_x86_sse2_mm_loadh_pd_boundary_min,
                "test_x86_sse2_mm_loadh_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_loadh_pd_boundary_max,
                "test_x86_sse2_mm_loadh_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_loadh_pd_boundary_zero,
                "test_x86_sse2_mm_loadh_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_loadh_pd_boundary_allones,
                "test_x86_sse2_mm_loadh_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_loadh_pd_boundary_mixed,
                "test_x86_sse2_mm_loadh_pd_boundary_mixed",
            ),
            (test_x86_sse2_mm_loadl_pd, "test_x86_sse2_mm_loadl_pd"),
            (test_x86_sse2_mm_loadl_pd_normal2, "test_x86_sse2_mm_loadl_pd_normal2"),
            (test_x86_sse2_mm_loadl_pd_normal3, "test_x86_sse2_mm_loadl_pd_normal3"),
            (
                test_x86_sse2_mm_loadl_pd_boundary_min,
                "test_x86_sse2_mm_loadl_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_loadl_pd_boundary_max,
                "test_x86_sse2_mm_loadl_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_loadl_pd_boundary_zero,
                "test_x86_sse2_mm_loadl_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_loadl_pd_boundary_allones,
                "test_x86_sse2_mm_loadl_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_loadl_pd_boundary_mixed,
                "test_x86_sse2_mm_loadl_pd_boundary_mixed",
            ),
            (test_x86_sse2_mm_stream_pd, "test_x86_sse2_mm_stream_pd"),
            (test_x86_sse2_mm_stream_pd_normal2, "test_x86_sse2_mm_stream_pd_normal2"),
            (test_x86_sse2_mm_stream_pd_normal3, "test_x86_sse2_mm_stream_pd_normal3"),
            (
                test_x86_sse2_mm_stream_pd_boundary_min,
                "test_x86_sse2_mm_stream_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_stream_pd_boundary_max,
                "test_x86_sse2_mm_stream_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_stream_pd_boundary_zero,
                "test_x86_sse2_mm_stream_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_stream_pd_boundary_allones,
                "test_x86_sse2_mm_stream_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_stream_pd_boundary_mixed,
                "test_x86_sse2_mm_stream_pd_boundary_mixed",
            ),
            (test_x86_sse2_mm_store_sd, "test_x86_sse2_mm_store_sd"),
            (test_x86_sse2_mm_store_sd_normal2, "test_x86_sse2_mm_store_sd_normal2"),
            (test_x86_sse2_mm_store_sd_normal3, "test_x86_sse2_mm_store_sd_normal3"),
            (
                test_x86_sse2_mm_store_sd_boundary_min,
                "test_x86_sse2_mm_store_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_store_sd_boundary_max,
                "test_x86_sse2_mm_store_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_store_sd_boundary_zero,
                "test_x86_sse2_mm_store_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_store_sd_boundary_allones,
                "test_x86_sse2_mm_store_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_store_sd_boundary_mixed,
                "test_x86_sse2_mm_store_sd_boundary_mixed",
            ),
            (test_x86_sse2_mm_store_pd, "test_x86_sse2_mm_store_pd"),
            (test_x86_sse2_mm_store_pd_normal2, "test_x86_sse2_mm_store_pd_normal2"),
            (test_x86_sse2_mm_store_pd_normal3, "test_x86_sse2_mm_store_pd_normal3"),
            (
                test_x86_sse2_mm_store_pd_boundary_min,
                "test_x86_sse2_mm_store_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_store_pd_boundary_max,
                "test_x86_sse2_mm_store_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_store_pd_boundary_zero,
                "test_x86_sse2_mm_store_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_store_pd_boundary_allones,
                "test_x86_sse2_mm_store_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_store_pd_boundary_mixed,
                "test_x86_sse2_mm_store_pd_boundary_mixed",
            ),
            (test_x86_sse2_mm_storeu_pd, "test_x86_sse2_mm_storeu_pd"),
            (test_x86_sse2_mm_storeu_pd_normal2, "test_x86_sse2_mm_storeu_pd_normal2"),
            (test_x86_sse2_mm_storeu_pd_normal3, "test_x86_sse2_mm_storeu_pd_normal3"),
            (
                test_x86_sse2_mm_storeu_pd_boundary_min,
                "test_x86_sse2_mm_storeu_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_storeu_pd_boundary_max,
                "test_x86_sse2_mm_storeu_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_storeu_pd_boundary_zero,
                "test_x86_sse2_mm_storeu_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_storeu_pd_boundary_allones,
                "test_x86_sse2_mm_storeu_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_storeu_pd_boundary_mixed,
                "test_x86_sse2_mm_storeu_pd_boundary_mixed",
            ),
            (test_x86_sse2_mm_storeu_si16, "test_x86_sse2_mm_storeu_si16"),
            (
                test_x86_sse2_mm_storeu_si16_normal2,
                "test_x86_sse2_mm_storeu_si16_normal2",
            ),
            (
                test_x86_sse2_mm_storeu_si16_normal3,
                "test_x86_sse2_mm_storeu_si16_normal3",
            ),
            (
                test_x86_sse2_mm_storeu_si16_boundary_min,
                "test_x86_sse2_mm_storeu_si16_boundary_min",
            ),
            (
                test_x86_sse2_mm_storeu_si16_boundary_max,
                "test_x86_sse2_mm_storeu_si16_boundary_max",
            ),
            (
                test_x86_sse2_mm_storeu_si16_boundary_zero,
                "test_x86_sse2_mm_storeu_si16_boundary_zero",
            ),
            (
                test_x86_sse2_mm_storeu_si16_boundary_allones,
                "test_x86_sse2_mm_storeu_si16_boundary_allones",
            ),
            (
                test_x86_sse2_mm_storeu_si16_boundary_mixed,
                "test_x86_sse2_mm_storeu_si16_boundary_mixed",
            ),
            (test_x86_sse2_mm_storeu_si32, "test_x86_sse2_mm_storeu_si32"),
            (
                test_x86_sse2_mm_storeu_si32_normal2,
                "test_x86_sse2_mm_storeu_si32_normal2",
            ),
            (
                test_x86_sse2_mm_storeu_si32_normal3,
                "test_x86_sse2_mm_storeu_si32_normal3",
            ),
            (
                test_x86_sse2_mm_storeu_si32_boundary_min,
                "test_x86_sse2_mm_storeu_si32_boundary_min",
            ),
            (
                test_x86_sse2_mm_storeu_si32_boundary_max,
                "test_x86_sse2_mm_storeu_si32_boundary_max",
            ),
            (
                test_x86_sse2_mm_storeu_si32_boundary_zero,
                "test_x86_sse2_mm_storeu_si32_boundary_zero",
            ),
            (
                test_x86_sse2_mm_storeu_si32_boundary_allones,
                "test_x86_sse2_mm_storeu_si32_boundary_allones",
            ),
            (
                test_x86_sse2_mm_storeu_si32_boundary_mixed,
                "test_x86_sse2_mm_storeu_si32_boundary_mixed",
            ),
            (test_x86_sse2_mm_storeu_si64, "test_x86_sse2_mm_storeu_si64"),
            (
                test_x86_sse2_mm_storeu_si64_normal2,
                "test_x86_sse2_mm_storeu_si64_normal2",
            ),
            (
                test_x86_sse2_mm_storeu_si64_normal3,
                "test_x86_sse2_mm_storeu_si64_normal3",
            ),
            (
                test_x86_sse2_mm_storeu_si64_boundary_min,
                "test_x86_sse2_mm_storeu_si64_boundary_min",
            ),
            (
                test_x86_sse2_mm_storeu_si64_boundary_max,
                "test_x86_sse2_mm_storeu_si64_boundary_max",
            ),
            (
                test_x86_sse2_mm_storeu_si64_boundary_zero,
                "test_x86_sse2_mm_storeu_si64_boundary_zero",
            ),
            (
                test_x86_sse2_mm_storeu_si64_boundary_allones,
                "test_x86_sse2_mm_storeu_si64_boundary_allones",
            ),
            (
                test_x86_sse2_mm_storeu_si64_boundary_mixed,
                "test_x86_sse2_mm_storeu_si64_boundary_mixed",
            ),
            (test_x86_sse2_mm_store1_pd, "test_x86_sse2_mm_store1_pd"),
            (test_x86_sse2_mm_store1_pd_normal2, "test_x86_sse2_mm_store1_pd_normal2"),
            (test_x86_sse2_mm_store1_pd_normal3, "test_x86_sse2_mm_store1_pd_normal3"),
            (
                test_x86_sse2_mm_store1_pd_boundary_min,
                "test_x86_sse2_mm_store1_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_store1_pd_boundary_max,
                "test_x86_sse2_mm_store1_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_store1_pd_boundary_zero,
                "test_x86_sse2_mm_store1_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_store1_pd_boundary_allones,
                "test_x86_sse2_mm_store1_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_store1_pd_boundary_mixed,
                "test_x86_sse2_mm_store1_pd_boundary_mixed",
            ),
            (test_x86_sse2_mm_store_pd1, "test_x86_sse2_mm_store_pd1"),
            (test_x86_sse2_mm_store_pd1_normal2, "test_x86_sse2_mm_store_pd1_normal2"),
            (test_x86_sse2_mm_store_pd1_normal3, "test_x86_sse2_mm_store_pd1_normal3"),
            (
                test_x86_sse2_mm_store_pd1_boundary_min,
                "test_x86_sse2_mm_store_pd1_boundary_min",
            ),
            (
                test_x86_sse2_mm_store_pd1_boundary_max,
                "test_x86_sse2_mm_store_pd1_boundary_max",
            ),
            (
                test_x86_sse2_mm_store_pd1_boundary_zero,
                "test_x86_sse2_mm_store_pd1_boundary_zero",
            ),
            (
                test_x86_sse2_mm_store_pd1_boundary_allones,
                "test_x86_sse2_mm_store_pd1_boundary_allones",
            ),
            (
                test_x86_sse2_mm_store_pd1_boundary_mixed,
                "test_x86_sse2_mm_store_pd1_boundary_mixed",
            ),
            (test_x86_sse2_mm_storer_pd, "test_x86_sse2_mm_storer_pd"),
            (test_x86_sse2_mm_storer_pd_normal2, "test_x86_sse2_mm_storer_pd_normal2"),
            (test_x86_sse2_mm_storer_pd_normal3, "test_x86_sse2_mm_storer_pd_normal3"),
            (
                test_x86_sse2_mm_storer_pd_boundary_min,
                "test_x86_sse2_mm_storer_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_storer_pd_boundary_max,
                "test_x86_sse2_mm_storer_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_storer_pd_boundary_zero,
                "test_x86_sse2_mm_storer_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_storer_pd_boundary_allones,
                "test_x86_sse2_mm_storer_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_storer_pd_boundary_mixed,
                "test_x86_sse2_mm_storer_pd_boundary_mixed",
            ),
            (test_x86_sse2_mm_storeh_pd, "test_x86_sse2_mm_storeh_pd"),
            (test_x86_sse2_mm_storeh_pd_normal2, "test_x86_sse2_mm_storeh_pd_normal2"),
            (test_x86_sse2_mm_storeh_pd_normal3, "test_x86_sse2_mm_storeh_pd_normal3"),
            (
                test_x86_sse2_mm_storeh_pd_boundary_min,
                "test_x86_sse2_mm_storeh_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_storeh_pd_boundary_max,
                "test_x86_sse2_mm_storeh_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_storeh_pd_boundary_zero,
                "test_x86_sse2_mm_storeh_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_storeh_pd_boundary_allones,
                "test_x86_sse2_mm_storeh_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_storeh_pd_boundary_mixed,
                "test_x86_sse2_mm_storeh_pd_boundary_mixed",
            ),
            (test_x86_sse2_mm_storel_pd, "test_x86_sse2_mm_storel_pd"),
            (test_x86_sse2_mm_storel_pd_normal2, "test_x86_sse2_mm_storel_pd_normal2"),
            (test_x86_sse2_mm_storel_pd_normal3, "test_x86_sse2_mm_storel_pd_normal3"),
            (
                test_x86_sse2_mm_storel_pd_boundary_min,
                "test_x86_sse2_mm_storel_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_storel_pd_boundary_max,
                "test_x86_sse2_mm_storel_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_storel_pd_boundary_zero,
                "test_x86_sse2_mm_storel_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_storel_pd_boundary_allones,
                "test_x86_sse2_mm_storel_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_storel_pd_boundary_mixed,
                "test_x86_sse2_mm_storel_pd_boundary_mixed",
            ),
            (test_x86_sse2_mm_load1_pd, "test_x86_sse2_mm_load1_pd"),
            (test_x86_sse2_mm_load_pd1, "test_x86_sse2_mm_load_pd1"),
            (test_x86_sse2_mm_loadr_pd, "test_x86_sse2_mm_loadr_pd"),
            (test_x86_sse2_mm_loadu_pd, "test_x86_sse2_mm_loadu_pd"),
            (test_x86_sse2_mm_loadu_si16, "test_x86_sse2_mm_loadu_si16"),
            (test_x86_sse2_mm_loadu_si32, "test_x86_sse2_mm_loadu_si32"),
            (test_x86_sse2_mm_loadu_si64, "test_x86_sse2_mm_loadu_si64"),
            (test_x86_sse2_mm_shuffle_pd, "test_x86_sse2_mm_shuffle_pd"),
            (
                test_x86_sse2_mm_shuffle_pd_normal2,
                "test_x86_sse2_mm_shuffle_pd_normal2",
            ),
            (
                test_x86_sse2_mm_shuffle_pd_normal3,
                "test_x86_sse2_mm_shuffle_pd_normal3",
            ),
            (
                test_x86_sse2_mm_shuffle_pd_boundary_min,
                "test_x86_sse2_mm_shuffle_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_shuffle_pd_boundary_max,
                "test_x86_sse2_mm_shuffle_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_shuffle_pd_boundary_zero,
                "test_x86_sse2_mm_shuffle_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_shuffle_pd_boundary_allones,
                "test_x86_sse2_mm_shuffle_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_shuffle_pd_boundary_mixed,
                "test_x86_sse2_mm_shuffle_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_shuffle_pd_asym_min_max,
                "test_x86_sse2_mm_shuffle_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_shuffle_pd_asym_max_min,
                "test_x86_sse2_mm_shuffle_pd_asym_max_min",
            ),
            (test_x86_sse2_mm_shuffle_pd_imm_1, "test_x86_sse2_mm_shuffle_pd_imm_1"),
            (
                test_x86_sse2_mm_shuffle_pd_imm_255,
                "test_x86_sse2_mm_shuffle_pd_imm_255",
            ),
            (test_x86_sse2_mm_shuffle_pd_imm_31, "test_x86_sse2_mm_shuffle_pd_imm_31"),
            (test_x86_sse2_mm_shuffle_pd_imm_32, "test_x86_sse2_mm_shuffle_pd_imm_32"),
            (test_x86_sse2_mm_move_sd, "test_x86_sse2_mm_move_sd"),
            (test_x86_sse2_mm_move_sd_normal2, "test_x86_sse2_mm_move_sd_normal2"),
            (test_x86_sse2_mm_move_sd_normal3, "test_x86_sse2_mm_move_sd_normal3"),
            (
                test_x86_sse2_mm_move_sd_boundary_min,
                "test_x86_sse2_mm_move_sd_boundary_min",
            ),
            (
                test_x86_sse2_mm_move_sd_boundary_max,
                "test_x86_sse2_mm_move_sd_boundary_max",
            ),
            (
                test_x86_sse2_mm_move_sd_boundary_zero,
                "test_x86_sse2_mm_move_sd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_move_sd_boundary_allones,
                "test_x86_sse2_mm_move_sd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_move_sd_boundary_mixed,
                "test_x86_sse2_mm_move_sd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_move_sd_asym_min_max,
                "test_x86_sse2_mm_move_sd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_move_sd_asym_max_min,
                "test_x86_sse2_mm_move_sd_asym_max_min",
            ),
            (test_x86_sse2_mm_castpd_ps, "test_x86_sse2_mm_castpd_ps"),
            (test_x86_sse2_mm_castpd_si128, "test_x86_sse2_mm_castpd_si128"),
            (
                test_x86_sse2_mm_castpd_si128_normal2,
                "test_x86_sse2_mm_castpd_si128_normal2",
            ),
            (
                test_x86_sse2_mm_castpd_si128_normal3,
                "test_x86_sse2_mm_castpd_si128_normal3",
            ),
            (
                test_x86_sse2_mm_castpd_si128_boundary_min,
                "test_x86_sse2_mm_castpd_si128_boundary_min",
            ),
            (
                test_x86_sse2_mm_castpd_si128_boundary_max,
                "test_x86_sse2_mm_castpd_si128_boundary_max",
            ),
            (
                test_x86_sse2_mm_castpd_si128_boundary_zero,
                "test_x86_sse2_mm_castpd_si128_boundary_zero",
            ),
            (
                test_x86_sse2_mm_castpd_si128_boundary_allones,
                "test_x86_sse2_mm_castpd_si128_boundary_allones",
            ),
            (
                test_x86_sse2_mm_castpd_si128_boundary_mixed,
                "test_x86_sse2_mm_castpd_si128_boundary_mixed",
            ),
            (test_x86_sse2_mm_castps_pd, "test_x86_sse2_mm_castps_pd"),
            (test_x86_sse2_mm_castps_si128, "test_x86_sse2_mm_castps_si128"),
            (
                test_x86_sse2_mm_castps_si128_normal2,
                "test_x86_sse2_mm_castps_si128_normal2",
            ),
            (
                test_x86_sse2_mm_castps_si128_normal3,
                "test_x86_sse2_mm_castps_si128_normal3",
            ),
            (
                test_x86_sse2_mm_castps_si128_boundary_min,
                "test_x86_sse2_mm_castps_si128_boundary_min",
            ),
            (
                test_x86_sse2_mm_castps_si128_boundary_max,
                "test_x86_sse2_mm_castps_si128_boundary_max",
            ),
            (
                test_x86_sse2_mm_castps_si128_boundary_zero,
                "test_x86_sse2_mm_castps_si128_boundary_zero",
            ),
            (
                test_x86_sse2_mm_castps_si128_boundary_allones,
                "test_x86_sse2_mm_castps_si128_boundary_allones",
            ),
            (
                test_x86_sse2_mm_castps_si128_boundary_mixed,
                "test_x86_sse2_mm_castps_si128_boundary_mixed",
            ),
            (test_x86_sse2_mm_castsi128_pd, "test_x86_sse2_mm_castsi128_pd"),
            (test_x86_sse2_mm_castsi128_ps, "test_x86_sse2_mm_castsi128_ps"),
            (test_x86_sse2_mm_undefined_pd, "test_x86_sse2_mm_undefined_pd"),
            (test_x86_sse2_mm_undefined_si128, "test_x86_sse2_mm_undefined_si128"),
            (test_x86_sse2_mm_unpackhi_pd, "test_x86_sse2_mm_unpackhi_pd"),
            (
                test_x86_sse2_mm_unpackhi_pd_normal2,
                "test_x86_sse2_mm_unpackhi_pd_normal2",
            ),
            (
                test_x86_sse2_mm_unpackhi_pd_normal3,
                "test_x86_sse2_mm_unpackhi_pd_normal3",
            ),
            (
                test_x86_sse2_mm_unpackhi_pd_boundary_min,
                "test_x86_sse2_mm_unpackhi_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_unpackhi_pd_boundary_max,
                "test_x86_sse2_mm_unpackhi_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_unpackhi_pd_boundary_zero,
                "test_x86_sse2_mm_unpackhi_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_unpackhi_pd_boundary_allones,
                "test_x86_sse2_mm_unpackhi_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_unpackhi_pd_boundary_mixed,
                "test_x86_sse2_mm_unpackhi_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_unpackhi_pd_asym_min_max,
                "test_x86_sse2_mm_unpackhi_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_unpackhi_pd_asym_max_min,
                "test_x86_sse2_mm_unpackhi_pd_asym_max_min",
            ),
            (test_x86_sse2_mm_unpacklo_pd, "test_x86_sse2_mm_unpacklo_pd"),
            (
                test_x86_sse2_mm_unpacklo_pd_normal2,
                "test_x86_sse2_mm_unpacklo_pd_normal2",
            ),
            (
                test_x86_sse2_mm_unpacklo_pd_normal3,
                "test_x86_sse2_mm_unpacklo_pd_normal3",
            ),
            (
                test_x86_sse2_mm_unpacklo_pd_boundary_min,
                "test_x86_sse2_mm_unpacklo_pd_boundary_min",
            ),
            (
                test_x86_sse2_mm_unpacklo_pd_boundary_max,
                "test_x86_sse2_mm_unpacklo_pd_boundary_max",
            ),
            (
                test_x86_sse2_mm_unpacklo_pd_boundary_zero,
                "test_x86_sse2_mm_unpacklo_pd_boundary_zero",
            ),
            (
                test_x86_sse2_mm_unpacklo_pd_boundary_allones,
                "test_x86_sse2_mm_unpacklo_pd_boundary_allones",
            ),
            (
                test_x86_sse2_mm_unpacklo_pd_boundary_mixed,
                "test_x86_sse2_mm_unpacklo_pd_boundary_mixed",
            ),
            (
                test_x86_sse2_mm_unpacklo_pd_asym_min_max,
                "test_x86_sse2_mm_unpacklo_pd_asym_min_max",
            ),
            (
                test_x86_sse2_mm_unpacklo_pd_asym_max_min,
                "test_x86_sse2_mm_unpacklo_pd_asym_max_min",
            ),
        ]
    }
}
