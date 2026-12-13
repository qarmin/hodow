mod svaba;
mod svabalb;
mod svabalt;
mod svabdlb;
mod svabdlt;
mod svadalp;
mod svadclb;
mod svadclt;
mod svaddhnb;
mod svaddhnt;
mod svaddlb;
mod svaddlbt;
mod svaddlt;
mod svaddp;
mod svaddwb;
mod svaddwt;
mod svaesd;
mod svaese;
mod svaesimc;
mod svaesmc;
mod svbcax;
mod svbdep;
mod svbext;
mod svbgrp;
mod svbsl;
mod svbsl1n;
mod svbsl2n;
mod svcadd;
mod svcdot;
mod svcmla;
mod svcvtlt;
mod svcvtnt;
mod svcvtx;
mod svcvtxnt;
mod sveor3;
mod sveorbt;
mod sveortb;
mod svhadd;
mod svhistcnt;
mod svhistseg;
mod svhsub;
mod svhsubr;
mod svlogb;
mod svmatch;
mod svmaxnmp;
mod svmaxp;
mod svminnmp;
mod svminp;
mod svmla;
mod svmlalb;
mod svmlalt;
mod svmls;
mod svmlslb;
mod svmlslt;
mod svmovlb;
mod svmovlt;
mod svmul;
mod svmullb;
mod svmullt;
mod svnbsl;
mod svnmatch;
mod svpmul;
mod svpmullb;
mod svpmullt;
mod svqabs;
mod svqadd;
mod svqcadd;
mod svqdmlalb;
mod svqdmlalbt;
mod svqdmlalt;
mod svqdmlslb;
mod svqdmlslbt;
mod svqdmlslt;
mod svqdmulh;
mod svqdmullb;
mod svqdmullt;
mod svqneg;
mod svqrdcmlah;
mod svqrdmlah;
mod svqrdmlsh;
mod svqrdmulh;
mod svqrshl;
mod svqrshrnb;
mod svqrshrnt;
mod svqrshrunb;
mod svqrshrunt;
mod svqshl;
mod svqshlu;
mod svqshrnb;
mod svqshrnt;
mod svqshrunb;
mod svqshrunt;
mod svqsub;
mod svqsubr;
mod svqxtnb;
mod svqxtnt;
mod svqxtunb;
mod svqxtunt;
mod svraddhnb;
mod svraddhnt;
mod svrax1;
mod svrecpe;
mod svrhadd;
mod svrshl;
mod svrshr;
mod svrshrnb;
mod svrshrnt;
mod svrsqrte;
mod svrsra;
mod svrsubhnb;
mod svrsubhnt;
mod svsbclb;
mod svsbclt;
mod svshllb;
mod svshllt;
mod svshrnb;
mod svshrnt;
mod svsli;
mod svsm4e;
mod svsm4ekey;
mod svsqadd;
mod svsra;
mod svsri;
mod svsubhnb;
mod svsubhnt;
mod svsublb;
mod svsublbt;
mod svsublt;
mod svsubltb;
mod svsubwb;
mod svsubwt;
mod svtbx;
mod svunpkhi;
mod svunpklo;
mod svuqadd;
mod svwhilege;
mod svwhilegt;
mod svxar;

use crate::cpu::auto_generated::aarch64::sve2::svaba::*;
use crate::cpu::auto_generated::aarch64::sve2::svabalb::*;
use crate::cpu::auto_generated::aarch64::sve2::svabalt::*;
use crate::cpu::auto_generated::aarch64::sve2::svabdlb::*;
use crate::cpu::auto_generated::aarch64::sve2::svabdlt::*;
use crate::cpu::auto_generated::aarch64::sve2::svadalp::*;
use crate::cpu::auto_generated::aarch64::sve2::svadclb::*;
use crate::cpu::auto_generated::aarch64::sve2::svadclt::*;
use crate::cpu::auto_generated::aarch64::sve2::svaddhnb::*;
use crate::cpu::auto_generated::aarch64::sve2::svaddhnt::*;
use crate::cpu::auto_generated::aarch64::sve2::svaddlb::*;
use crate::cpu::auto_generated::aarch64::sve2::svaddlbt::*;
use crate::cpu::auto_generated::aarch64::sve2::svaddlt::*;
use crate::cpu::auto_generated::aarch64::sve2::svaddp::*;
use crate::cpu::auto_generated::aarch64::sve2::svaddwb::*;
use crate::cpu::auto_generated::aarch64::sve2::svaddwt::*;
use crate::cpu::auto_generated::aarch64::sve2::svaesd::*;
use crate::cpu::auto_generated::aarch64::sve2::svaese::*;
use crate::cpu::auto_generated::aarch64::sve2::svaesimc::*;
use crate::cpu::auto_generated::aarch64::sve2::svaesmc::*;
use crate::cpu::auto_generated::aarch64::sve2::svbcax::*;
use crate::cpu::auto_generated::aarch64::sve2::svbdep::*;
use crate::cpu::auto_generated::aarch64::sve2::svbext::*;
use crate::cpu::auto_generated::aarch64::sve2::svbgrp::*;
use crate::cpu::auto_generated::aarch64::sve2::svbsl::*;
use crate::cpu::auto_generated::aarch64::sve2::svbsl1n::*;
use crate::cpu::auto_generated::aarch64::sve2::svbsl2n::*;
use crate::cpu::auto_generated::aarch64::sve2::svcadd::*;
use crate::cpu::auto_generated::aarch64::sve2::svcdot::*;
use crate::cpu::auto_generated::aarch64::sve2::svcmla::*;
use crate::cpu::auto_generated::aarch64::sve2::svcvtlt::*;
use crate::cpu::auto_generated::aarch64::sve2::svcvtnt::*;
use crate::cpu::auto_generated::aarch64::sve2::svcvtx::*;
use crate::cpu::auto_generated::aarch64::sve2::svcvtxnt::*;
use crate::cpu::auto_generated::aarch64::sve2::sveor3::*;
use crate::cpu::auto_generated::aarch64::sve2::sveorbt::*;
use crate::cpu::auto_generated::aarch64::sve2::sveortb::*;
use crate::cpu::auto_generated::aarch64::sve2::svhadd::*;
use crate::cpu::auto_generated::aarch64::sve2::svhistcnt::*;
use crate::cpu::auto_generated::aarch64::sve2::svhistseg::*;
use crate::cpu::auto_generated::aarch64::sve2::svhsub::*;
use crate::cpu::auto_generated::aarch64::sve2::svhsubr::*;
use crate::cpu::auto_generated::aarch64::sve2::svlogb::*;
use crate::cpu::auto_generated::aarch64::sve2::svmatch::*;
use crate::cpu::auto_generated::aarch64::sve2::svmaxnmp::*;
use crate::cpu::auto_generated::aarch64::sve2::svmaxp::*;
use crate::cpu::auto_generated::aarch64::sve2::svminnmp::*;
use crate::cpu::auto_generated::aarch64::sve2::svminp::*;
use crate::cpu::auto_generated::aarch64::sve2::svmla::*;
use crate::cpu::auto_generated::aarch64::sve2::svmlalb::*;
use crate::cpu::auto_generated::aarch64::sve2::svmlalt::*;
use crate::cpu::auto_generated::aarch64::sve2::svmls::*;
use crate::cpu::auto_generated::aarch64::sve2::svmlslb::*;
use crate::cpu::auto_generated::aarch64::sve2::svmlslt::*;
use crate::cpu::auto_generated::aarch64::sve2::svmovlb::*;
use crate::cpu::auto_generated::aarch64::sve2::svmovlt::*;
use crate::cpu::auto_generated::aarch64::sve2::svmul::*;
use crate::cpu::auto_generated::aarch64::sve2::svmullb::*;
use crate::cpu::auto_generated::aarch64::sve2::svmullt::*;
use crate::cpu::auto_generated::aarch64::sve2::svnbsl::*;
use crate::cpu::auto_generated::aarch64::sve2::svnmatch::*;
use crate::cpu::auto_generated::aarch64::sve2::svpmul::*;
use crate::cpu::auto_generated::aarch64::sve2::svpmullb::*;
use crate::cpu::auto_generated::aarch64::sve2::svpmullt::*;
use crate::cpu::auto_generated::aarch64::sve2::svqabs::*;
use crate::cpu::auto_generated::aarch64::sve2::svqadd::*;
use crate::cpu::auto_generated::aarch64::sve2::svqcadd::*;
use crate::cpu::auto_generated::aarch64::sve2::svqdmlalb::*;
use crate::cpu::auto_generated::aarch64::sve2::svqdmlalbt::*;
use crate::cpu::auto_generated::aarch64::sve2::svqdmlalt::*;
use crate::cpu::auto_generated::aarch64::sve2::svqdmlslb::*;
use crate::cpu::auto_generated::aarch64::sve2::svqdmlslbt::*;
use crate::cpu::auto_generated::aarch64::sve2::svqdmlslt::*;
use crate::cpu::auto_generated::aarch64::sve2::svqdmulh::*;
use crate::cpu::auto_generated::aarch64::sve2::svqdmullb::*;
use crate::cpu::auto_generated::aarch64::sve2::svqdmullt::*;
use crate::cpu::auto_generated::aarch64::sve2::svqneg::*;
use crate::cpu::auto_generated::aarch64::sve2::svqrdcmlah::*;
use crate::cpu::auto_generated::aarch64::sve2::svqrdmlah::*;
use crate::cpu::auto_generated::aarch64::sve2::svqrdmlsh::*;
use crate::cpu::auto_generated::aarch64::sve2::svqrdmulh::*;
use crate::cpu::auto_generated::aarch64::sve2::svqrshl::*;
use crate::cpu::auto_generated::aarch64::sve2::svqrshrnb::*;
use crate::cpu::auto_generated::aarch64::sve2::svqrshrnt::*;
use crate::cpu::auto_generated::aarch64::sve2::svqrshrunb::*;
use crate::cpu::auto_generated::aarch64::sve2::svqrshrunt::*;
use crate::cpu::auto_generated::aarch64::sve2::svqshl::*;
use crate::cpu::auto_generated::aarch64::sve2::svqshlu::*;
use crate::cpu::auto_generated::aarch64::sve2::svqshrnb::*;
use crate::cpu::auto_generated::aarch64::sve2::svqshrnt::*;
use crate::cpu::auto_generated::aarch64::sve2::svqshrunb::*;
use crate::cpu::auto_generated::aarch64::sve2::svqshrunt::*;
use crate::cpu::auto_generated::aarch64::sve2::svqsub::*;
use crate::cpu::auto_generated::aarch64::sve2::svqsubr::*;
use crate::cpu::auto_generated::aarch64::sve2::svqxtnb::*;
use crate::cpu::auto_generated::aarch64::sve2::svqxtnt::*;
use crate::cpu::auto_generated::aarch64::sve2::svqxtunb::*;
use crate::cpu::auto_generated::aarch64::sve2::svqxtunt::*;
use crate::cpu::auto_generated::aarch64::sve2::svraddhnb::*;
use crate::cpu::auto_generated::aarch64::sve2::svraddhnt::*;
use crate::cpu::auto_generated::aarch64::sve2::svrax1::*;
use crate::cpu::auto_generated::aarch64::sve2::svrecpe::*;
use crate::cpu::auto_generated::aarch64::sve2::svrhadd::*;
use crate::cpu::auto_generated::aarch64::sve2::svrshl::*;
use crate::cpu::auto_generated::aarch64::sve2::svrshr::*;
use crate::cpu::auto_generated::aarch64::sve2::svrshrnb::*;
use crate::cpu::auto_generated::aarch64::sve2::svrshrnt::*;
use crate::cpu::auto_generated::aarch64::sve2::svrsqrte::*;
use crate::cpu::auto_generated::aarch64::sve2::svrsra::*;
use crate::cpu::auto_generated::aarch64::sve2::svrsubhnb::*;
use crate::cpu::auto_generated::aarch64::sve2::svrsubhnt::*;
use crate::cpu::auto_generated::aarch64::sve2::svsbclb::*;
use crate::cpu::auto_generated::aarch64::sve2::svsbclt::*;
use crate::cpu::auto_generated::aarch64::sve2::svshllb::*;
use crate::cpu::auto_generated::aarch64::sve2::svshllt::*;
use crate::cpu::auto_generated::aarch64::sve2::svshrnb::*;
use crate::cpu::auto_generated::aarch64::sve2::svshrnt::*;
use crate::cpu::auto_generated::aarch64::sve2::svsli::*;
use crate::cpu::auto_generated::aarch64::sve2::svsm4e::*;
use crate::cpu::auto_generated::aarch64::sve2::svsm4ekey::*;
use crate::cpu::auto_generated::aarch64::sve2::svsqadd::*;
use crate::cpu::auto_generated::aarch64::sve2::svsra::*;
use crate::cpu::auto_generated::aarch64::sve2::svsri::*;
use crate::cpu::auto_generated::aarch64::sve2::svsubhnb::*;
use crate::cpu::auto_generated::aarch64::sve2::svsubhnt::*;
use crate::cpu::auto_generated::aarch64::sve2::svsublb::*;
use crate::cpu::auto_generated::aarch64::sve2::svsublbt::*;
use crate::cpu::auto_generated::aarch64::sve2::svsublt::*;
use crate::cpu::auto_generated::aarch64::sve2::svsubltb::*;
use crate::cpu::auto_generated::aarch64::sve2::svsubwb::*;
use crate::cpu::auto_generated::aarch64::sve2::svsubwt::*;
use crate::cpu::auto_generated::aarch64::sve2::svtbx::*;
use crate::cpu::auto_generated::aarch64::sve2::svunpkhi::*;
use crate::cpu::auto_generated::aarch64::sve2::svunpklo::*;
use crate::cpu::auto_generated::aarch64::sve2::svuqadd::*;
use crate::cpu::auto_generated::aarch64::sve2::svwhilege::*;
use crate::cpu::auto_generated::aarch64::sve2::svwhilegt::*;
use crate::cpu::auto_generated::aarch64::sve2::svxar::*;

use crate::cpu::{ExtensionTest, TestFunction};

#[allow(non_camel_case_types)]
pub struct SVE2;

impl ExtensionTest for SVE2 {
    fn get_name() -> &'static str {
        "aarch64::SVE2"
    }

    fn get_tests() -> &'static [(TestFunction, &'static str)] {
        &[
            (test_aarch64_sve2_svaba_s8, "test_aarch64_sve2_svaba_s8"),
            (test_aarch64_sve2_svaba_n_s8, "test_aarch64_sve2_svaba_n_s8"),
            (test_aarch64_sve2_svaba_s16, "test_aarch64_sve2_svaba_s16"),
            (test_aarch64_sve2_svaba_n_s16, "test_aarch64_sve2_svaba_n_s16"),
            (test_aarch64_sve2_svaba_s32, "test_aarch64_sve2_svaba_s32"),
            (test_aarch64_sve2_svaba_n_s32, "test_aarch64_sve2_svaba_n_s32"),
            (test_aarch64_sve2_svaba_s64, "test_aarch64_sve2_svaba_s64"),
            (test_aarch64_sve2_svaba_n_s64, "test_aarch64_sve2_svaba_n_s64"),
            (test_aarch64_sve2_svaba_u8, "test_aarch64_sve2_svaba_u8"),
            (test_aarch64_sve2_svaba_n_u8, "test_aarch64_sve2_svaba_n_u8"),
            (test_aarch64_sve2_svaba_u16, "test_aarch64_sve2_svaba_u16"),
            (test_aarch64_sve2_svaba_n_u16, "test_aarch64_sve2_svaba_n_u16"),
            (test_aarch64_sve2_svaba_u32, "test_aarch64_sve2_svaba_u32"),
            (test_aarch64_sve2_svaba_n_u32, "test_aarch64_sve2_svaba_n_u32"),
            (test_aarch64_sve2_svaba_u64, "test_aarch64_sve2_svaba_u64"),
            (test_aarch64_sve2_svaba_n_u64, "test_aarch64_sve2_svaba_n_u64"),
            (test_aarch64_sve2_svabalb_s16, "test_aarch64_sve2_svabalb_s16"),
            (test_aarch64_sve2_svabalb_n_s16, "test_aarch64_sve2_svabalb_n_s16"),
            (test_aarch64_sve2_svabalb_s32, "test_aarch64_sve2_svabalb_s32"),
            (test_aarch64_sve2_svabalb_n_s32, "test_aarch64_sve2_svabalb_n_s32"),
            (test_aarch64_sve2_svabalb_s64, "test_aarch64_sve2_svabalb_s64"),
            (test_aarch64_sve2_svabalb_n_s64, "test_aarch64_sve2_svabalb_n_s64"),
            (test_aarch64_sve2_svabalb_u16, "test_aarch64_sve2_svabalb_u16"),
            (test_aarch64_sve2_svabalb_n_u16, "test_aarch64_sve2_svabalb_n_u16"),
            (test_aarch64_sve2_svabalb_u32, "test_aarch64_sve2_svabalb_u32"),
            (test_aarch64_sve2_svabalb_n_u32, "test_aarch64_sve2_svabalb_n_u32"),
            (test_aarch64_sve2_svabalb_u64, "test_aarch64_sve2_svabalb_u64"),
            (test_aarch64_sve2_svabalb_n_u64, "test_aarch64_sve2_svabalb_n_u64"),
            (test_aarch64_sve2_svabalt_s16, "test_aarch64_sve2_svabalt_s16"),
            (test_aarch64_sve2_svabalt_n_s16, "test_aarch64_sve2_svabalt_n_s16"),
            (test_aarch64_sve2_svabalt_s32, "test_aarch64_sve2_svabalt_s32"),
            (test_aarch64_sve2_svabalt_n_s32, "test_aarch64_sve2_svabalt_n_s32"),
            (test_aarch64_sve2_svabalt_s64, "test_aarch64_sve2_svabalt_s64"),
            (test_aarch64_sve2_svabalt_n_s64, "test_aarch64_sve2_svabalt_n_s64"),
            (test_aarch64_sve2_svabalt_u16, "test_aarch64_sve2_svabalt_u16"),
            (test_aarch64_sve2_svabalt_n_u16, "test_aarch64_sve2_svabalt_n_u16"),
            (test_aarch64_sve2_svabalt_u32, "test_aarch64_sve2_svabalt_u32"),
            (test_aarch64_sve2_svabalt_n_u32, "test_aarch64_sve2_svabalt_n_u32"),
            (test_aarch64_sve2_svabalt_u64, "test_aarch64_sve2_svabalt_u64"),
            (test_aarch64_sve2_svabalt_n_u64, "test_aarch64_sve2_svabalt_n_u64"),
            (test_aarch64_sve2_svabdlb_s16, "test_aarch64_sve2_svabdlb_s16"),
            (test_aarch64_sve2_svabdlb_n_s16, "test_aarch64_sve2_svabdlb_n_s16"),
            (test_aarch64_sve2_svabdlb_s32, "test_aarch64_sve2_svabdlb_s32"),
            (test_aarch64_sve2_svabdlb_n_s32, "test_aarch64_sve2_svabdlb_n_s32"),
            (test_aarch64_sve2_svabdlb_s64, "test_aarch64_sve2_svabdlb_s64"),
            (test_aarch64_sve2_svabdlb_n_s64, "test_aarch64_sve2_svabdlb_n_s64"),
            (test_aarch64_sve2_svabdlb_u16, "test_aarch64_sve2_svabdlb_u16"),
            (test_aarch64_sve2_svabdlb_n_u16, "test_aarch64_sve2_svabdlb_n_u16"),
            (test_aarch64_sve2_svabdlb_u32, "test_aarch64_sve2_svabdlb_u32"),
            (test_aarch64_sve2_svabdlb_n_u32, "test_aarch64_sve2_svabdlb_n_u32"),
            (test_aarch64_sve2_svabdlb_u64, "test_aarch64_sve2_svabdlb_u64"),
            (test_aarch64_sve2_svabdlb_n_u64, "test_aarch64_sve2_svabdlb_n_u64"),
            (test_aarch64_sve2_svabdlt_s16, "test_aarch64_sve2_svabdlt_s16"),
            (test_aarch64_sve2_svabdlt_n_s16, "test_aarch64_sve2_svabdlt_n_s16"),
            (test_aarch64_sve2_svabdlt_s32, "test_aarch64_sve2_svabdlt_s32"),
            (test_aarch64_sve2_svabdlt_n_s32, "test_aarch64_sve2_svabdlt_n_s32"),
            (test_aarch64_sve2_svabdlt_s64, "test_aarch64_sve2_svabdlt_s64"),
            (test_aarch64_sve2_svabdlt_n_s64, "test_aarch64_sve2_svabdlt_n_s64"),
            (test_aarch64_sve2_svabdlt_u16, "test_aarch64_sve2_svabdlt_u16"),
            (test_aarch64_sve2_svabdlt_n_u16, "test_aarch64_sve2_svabdlt_n_u16"),
            (test_aarch64_sve2_svabdlt_u32, "test_aarch64_sve2_svabdlt_u32"),
            (test_aarch64_sve2_svabdlt_n_u32, "test_aarch64_sve2_svabdlt_n_u32"),
            (test_aarch64_sve2_svabdlt_u64, "test_aarch64_sve2_svabdlt_u64"),
            (test_aarch64_sve2_svabdlt_n_u64, "test_aarch64_sve2_svabdlt_n_u64"),
            (test_aarch64_sve2_svadalp_s16_m, "test_aarch64_sve2_svadalp_s16_m"),
            (test_aarch64_sve2_svadalp_s16_x, "test_aarch64_sve2_svadalp_s16_x"),
            (test_aarch64_sve2_svadalp_s16_z, "test_aarch64_sve2_svadalp_s16_z"),
            (test_aarch64_sve2_svadalp_s32_m, "test_aarch64_sve2_svadalp_s32_m"),
            (test_aarch64_sve2_svadalp_s32_x, "test_aarch64_sve2_svadalp_s32_x"),
            (test_aarch64_sve2_svadalp_s32_z, "test_aarch64_sve2_svadalp_s32_z"),
            (test_aarch64_sve2_svadalp_s64_m, "test_aarch64_sve2_svadalp_s64_m"),
            (test_aarch64_sve2_svadalp_s64_x, "test_aarch64_sve2_svadalp_s64_x"),
            (test_aarch64_sve2_svadalp_s64_z, "test_aarch64_sve2_svadalp_s64_z"),
            (test_aarch64_sve2_svadalp_u16_m, "test_aarch64_sve2_svadalp_u16_m"),
            (test_aarch64_sve2_svadalp_u16_x, "test_aarch64_sve2_svadalp_u16_x"),
            (test_aarch64_sve2_svadalp_u16_z, "test_aarch64_sve2_svadalp_u16_z"),
            (test_aarch64_sve2_svadalp_u32_m, "test_aarch64_sve2_svadalp_u32_m"),
            (test_aarch64_sve2_svadalp_u32_x, "test_aarch64_sve2_svadalp_u32_x"),
            (test_aarch64_sve2_svadalp_u32_z, "test_aarch64_sve2_svadalp_u32_z"),
            (test_aarch64_sve2_svadalp_u64_m, "test_aarch64_sve2_svadalp_u64_m"),
            (test_aarch64_sve2_svadalp_u64_x, "test_aarch64_sve2_svadalp_u64_x"),
            (test_aarch64_sve2_svadalp_u64_z, "test_aarch64_sve2_svadalp_u64_z"),
            (test_aarch64_sve2_svadclb_u32, "test_aarch64_sve2_svadclb_u32"),
            (test_aarch64_sve2_svadclb_n_u32, "test_aarch64_sve2_svadclb_n_u32"),
            (test_aarch64_sve2_svadclb_u64, "test_aarch64_sve2_svadclb_u64"),
            (test_aarch64_sve2_svadclb_n_u64, "test_aarch64_sve2_svadclb_n_u64"),
            (test_aarch64_sve2_svadclt_u32, "test_aarch64_sve2_svadclt_u32"),
            (test_aarch64_sve2_svadclt_n_u32, "test_aarch64_sve2_svadclt_n_u32"),
            (test_aarch64_sve2_svadclt_u64, "test_aarch64_sve2_svadclt_u64"),
            (test_aarch64_sve2_svadclt_n_u64, "test_aarch64_sve2_svadclt_n_u64"),
            (test_aarch64_sve2_svaddhnb_s16, "test_aarch64_sve2_svaddhnb_s16"),
            (test_aarch64_sve2_svaddhnb_n_s16, "test_aarch64_sve2_svaddhnb_n_s16"),
            (test_aarch64_sve2_svaddhnb_s32, "test_aarch64_sve2_svaddhnb_s32"),
            (test_aarch64_sve2_svaddhnb_n_s32, "test_aarch64_sve2_svaddhnb_n_s32"),
            (test_aarch64_sve2_svaddhnb_s64, "test_aarch64_sve2_svaddhnb_s64"),
            (test_aarch64_sve2_svaddhnb_n_s64, "test_aarch64_sve2_svaddhnb_n_s64"),
            (test_aarch64_sve2_svaddhnb_u16, "test_aarch64_sve2_svaddhnb_u16"),
            (test_aarch64_sve2_svaddhnb_n_u16, "test_aarch64_sve2_svaddhnb_n_u16"),
            (test_aarch64_sve2_svaddhnb_u32, "test_aarch64_sve2_svaddhnb_u32"),
            (test_aarch64_sve2_svaddhnb_n_u32, "test_aarch64_sve2_svaddhnb_n_u32"),
            (test_aarch64_sve2_svaddhnb_u64, "test_aarch64_sve2_svaddhnb_u64"),
            (test_aarch64_sve2_svaddhnb_n_u64, "test_aarch64_sve2_svaddhnb_n_u64"),
            (test_aarch64_sve2_svaddhnt_s16, "test_aarch64_sve2_svaddhnt_s16"),
            (test_aarch64_sve2_svaddhnt_n_s16, "test_aarch64_sve2_svaddhnt_n_s16"),
            (test_aarch64_sve2_svaddhnt_s32, "test_aarch64_sve2_svaddhnt_s32"),
            (test_aarch64_sve2_svaddhnt_n_s32, "test_aarch64_sve2_svaddhnt_n_s32"),
            (test_aarch64_sve2_svaddhnt_s64, "test_aarch64_sve2_svaddhnt_s64"),
            (test_aarch64_sve2_svaddhnt_n_s64, "test_aarch64_sve2_svaddhnt_n_s64"),
            (test_aarch64_sve2_svaddhnt_u16, "test_aarch64_sve2_svaddhnt_u16"),
            (test_aarch64_sve2_svaddhnt_n_u16, "test_aarch64_sve2_svaddhnt_n_u16"),
            (test_aarch64_sve2_svaddhnt_u32, "test_aarch64_sve2_svaddhnt_u32"),
            (test_aarch64_sve2_svaddhnt_n_u32, "test_aarch64_sve2_svaddhnt_n_u32"),
            (test_aarch64_sve2_svaddhnt_u64, "test_aarch64_sve2_svaddhnt_u64"),
            (test_aarch64_sve2_svaddhnt_n_u64, "test_aarch64_sve2_svaddhnt_n_u64"),
            (test_aarch64_sve2_svaddlb_s16, "test_aarch64_sve2_svaddlb_s16"),
            (test_aarch64_sve2_svaddlb_n_s16, "test_aarch64_sve2_svaddlb_n_s16"),
            (test_aarch64_sve2_svaddlb_s32, "test_aarch64_sve2_svaddlb_s32"),
            (test_aarch64_sve2_svaddlb_n_s32, "test_aarch64_sve2_svaddlb_n_s32"),
            (test_aarch64_sve2_svaddlb_s64, "test_aarch64_sve2_svaddlb_s64"),
            (test_aarch64_sve2_svaddlb_n_s64, "test_aarch64_sve2_svaddlb_n_s64"),
            (test_aarch64_sve2_svaddlb_u16, "test_aarch64_sve2_svaddlb_u16"),
            (test_aarch64_sve2_svaddlb_n_u16, "test_aarch64_sve2_svaddlb_n_u16"),
            (test_aarch64_sve2_svaddlb_u32, "test_aarch64_sve2_svaddlb_u32"),
            (test_aarch64_sve2_svaddlb_n_u32, "test_aarch64_sve2_svaddlb_n_u32"),
            (test_aarch64_sve2_svaddlb_u64, "test_aarch64_sve2_svaddlb_u64"),
            (test_aarch64_sve2_svaddlb_n_u64, "test_aarch64_sve2_svaddlb_n_u64"),
            (test_aarch64_sve2_svaddlbt_s16, "test_aarch64_sve2_svaddlbt_s16"),
            (test_aarch64_sve2_svaddlbt_n_s16, "test_aarch64_sve2_svaddlbt_n_s16"),
            (test_aarch64_sve2_svaddlbt_s32, "test_aarch64_sve2_svaddlbt_s32"),
            (test_aarch64_sve2_svaddlbt_n_s32, "test_aarch64_sve2_svaddlbt_n_s32"),
            (test_aarch64_sve2_svaddlbt_s64, "test_aarch64_sve2_svaddlbt_s64"),
            (test_aarch64_sve2_svaddlbt_n_s64, "test_aarch64_sve2_svaddlbt_n_s64"),
            (test_aarch64_sve2_svaddlt_s16, "test_aarch64_sve2_svaddlt_s16"),
            (test_aarch64_sve2_svaddlt_n_s16, "test_aarch64_sve2_svaddlt_n_s16"),
            (test_aarch64_sve2_svaddlt_s32, "test_aarch64_sve2_svaddlt_s32"),
            (test_aarch64_sve2_svaddlt_n_s32, "test_aarch64_sve2_svaddlt_n_s32"),
            (test_aarch64_sve2_svaddlt_s64, "test_aarch64_sve2_svaddlt_s64"),
            (test_aarch64_sve2_svaddlt_n_s64, "test_aarch64_sve2_svaddlt_n_s64"),
            (test_aarch64_sve2_svaddlt_u16, "test_aarch64_sve2_svaddlt_u16"),
            (test_aarch64_sve2_svaddlt_n_u16, "test_aarch64_sve2_svaddlt_n_u16"),
            (test_aarch64_sve2_svaddlt_u32, "test_aarch64_sve2_svaddlt_u32"),
            (test_aarch64_sve2_svaddlt_n_u32, "test_aarch64_sve2_svaddlt_n_u32"),
            (test_aarch64_sve2_svaddlt_u64, "test_aarch64_sve2_svaddlt_u64"),
            (test_aarch64_sve2_svaddlt_n_u64, "test_aarch64_sve2_svaddlt_n_u64"),
            (test_aarch64_sve2_svaddp_f32_m, "test_aarch64_sve2_svaddp_f32_m"),
            (test_aarch64_sve2_svaddp_f32_x, "test_aarch64_sve2_svaddp_f32_x"),
            (test_aarch64_sve2_svaddp_f64_m, "test_aarch64_sve2_svaddp_f64_m"),
            (test_aarch64_sve2_svaddp_f64_x, "test_aarch64_sve2_svaddp_f64_x"),
            (test_aarch64_sve2_svaddp_s8_m, "test_aarch64_sve2_svaddp_s8_m"),
            (test_aarch64_sve2_svaddp_s8_x, "test_aarch64_sve2_svaddp_s8_x"),
            (test_aarch64_sve2_svaddp_s16_m, "test_aarch64_sve2_svaddp_s16_m"),
            (test_aarch64_sve2_svaddp_s16_x, "test_aarch64_sve2_svaddp_s16_x"),
            (test_aarch64_sve2_svaddp_s32_m, "test_aarch64_sve2_svaddp_s32_m"),
            (test_aarch64_sve2_svaddp_s32_x, "test_aarch64_sve2_svaddp_s32_x"),
            (test_aarch64_sve2_svaddp_s64_m, "test_aarch64_sve2_svaddp_s64_m"),
            (test_aarch64_sve2_svaddp_s64_x, "test_aarch64_sve2_svaddp_s64_x"),
            (test_aarch64_sve2_svaddp_u8_m, "test_aarch64_sve2_svaddp_u8_m"),
            (test_aarch64_sve2_svaddp_u8_x, "test_aarch64_sve2_svaddp_u8_x"),
            (test_aarch64_sve2_svaddp_u16_m, "test_aarch64_sve2_svaddp_u16_m"),
            (test_aarch64_sve2_svaddp_u16_x, "test_aarch64_sve2_svaddp_u16_x"),
            (test_aarch64_sve2_svaddp_u32_m, "test_aarch64_sve2_svaddp_u32_m"),
            (test_aarch64_sve2_svaddp_u32_x, "test_aarch64_sve2_svaddp_u32_x"),
            (test_aarch64_sve2_svaddp_u64_m, "test_aarch64_sve2_svaddp_u64_m"),
            (test_aarch64_sve2_svaddp_u64_x, "test_aarch64_sve2_svaddp_u64_x"),
            (test_aarch64_sve2_svaddwb_s16, "test_aarch64_sve2_svaddwb_s16"),
            (test_aarch64_sve2_svaddwb_n_s16, "test_aarch64_sve2_svaddwb_n_s16"),
            (test_aarch64_sve2_svaddwb_s32, "test_aarch64_sve2_svaddwb_s32"),
            (test_aarch64_sve2_svaddwb_n_s32, "test_aarch64_sve2_svaddwb_n_s32"),
            (test_aarch64_sve2_svaddwb_s64, "test_aarch64_sve2_svaddwb_s64"),
            (test_aarch64_sve2_svaddwb_n_s64, "test_aarch64_sve2_svaddwb_n_s64"),
            (test_aarch64_sve2_svaddwb_u16, "test_aarch64_sve2_svaddwb_u16"),
            (test_aarch64_sve2_svaddwb_n_u16, "test_aarch64_sve2_svaddwb_n_u16"),
            (test_aarch64_sve2_svaddwb_u32, "test_aarch64_sve2_svaddwb_u32"),
            (test_aarch64_sve2_svaddwb_n_u32, "test_aarch64_sve2_svaddwb_n_u32"),
            (test_aarch64_sve2_svaddwb_u64, "test_aarch64_sve2_svaddwb_u64"),
            (test_aarch64_sve2_svaddwb_n_u64, "test_aarch64_sve2_svaddwb_n_u64"),
            (test_aarch64_sve2_svaddwt_s16, "test_aarch64_sve2_svaddwt_s16"),
            (test_aarch64_sve2_svaddwt_n_s16, "test_aarch64_sve2_svaddwt_n_s16"),
            (test_aarch64_sve2_svaddwt_s32, "test_aarch64_sve2_svaddwt_s32"),
            (test_aarch64_sve2_svaddwt_n_s32, "test_aarch64_sve2_svaddwt_n_s32"),
            (test_aarch64_sve2_svaddwt_s64, "test_aarch64_sve2_svaddwt_s64"),
            (test_aarch64_sve2_svaddwt_n_s64, "test_aarch64_sve2_svaddwt_n_s64"),
            (test_aarch64_sve2_svaddwt_u16, "test_aarch64_sve2_svaddwt_u16"),
            (test_aarch64_sve2_svaddwt_n_u16, "test_aarch64_sve2_svaddwt_n_u16"),
            (test_aarch64_sve2_svaddwt_u32, "test_aarch64_sve2_svaddwt_u32"),
            (test_aarch64_sve2_svaddwt_n_u32, "test_aarch64_sve2_svaddwt_n_u32"),
            (test_aarch64_sve2_svaddwt_u64, "test_aarch64_sve2_svaddwt_u64"),
            (test_aarch64_sve2_svaddwt_n_u64, "test_aarch64_sve2_svaddwt_n_u64"),
            (test_aarch64_sve2_svaesd_u8, "test_aarch64_sve2_svaesd_u8"),
            (test_aarch64_sve2_svaese_u8, "test_aarch64_sve2_svaese_u8"),
            (test_aarch64_sve2_svaesimc_u8, "test_aarch64_sve2_svaesimc_u8"),
            (test_aarch64_sve2_svaesmc_u8, "test_aarch64_sve2_svaesmc_u8"),
            (test_aarch64_sve2_svbcax_s8, "test_aarch64_sve2_svbcax_s8"),
            (test_aarch64_sve2_svbcax_n_s8, "test_aarch64_sve2_svbcax_n_s8"),
            (test_aarch64_sve2_svbcax_s16, "test_aarch64_sve2_svbcax_s16"),
            (test_aarch64_sve2_svbcax_n_s16, "test_aarch64_sve2_svbcax_n_s16"),
            (test_aarch64_sve2_svbcax_s32, "test_aarch64_sve2_svbcax_s32"),
            (test_aarch64_sve2_svbcax_n_s32, "test_aarch64_sve2_svbcax_n_s32"),
            (test_aarch64_sve2_svbcax_s64, "test_aarch64_sve2_svbcax_s64"),
            (test_aarch64_sve2_svbcax_n_s64, "test_aarch64_sve2_svbcax_n_s64"),
            (test_aarch64_sve2_svbcax_u8, "test_aarch64_sve2_svbcax_u8"),
            (test_aarch64_sve2_svbcax_n_u8, "test_aarch64_sve2_svbcax_n_u8"),
            (test_aarch64_sve2_svbcax_u16, "test_aarch64_sve2_svbcax_u16"),
            (test_aarch64_sve2_svbcax_n_u16, "test_aarch64_sve2_svbcax_n_u16"),
            (test_aarch64_sve2_svbcax_u32, "test_aarch64_sve2_svbcax_u32"),
            (test_aarch64_sve2_svbcax_n_u32, "test_aarch64_sve2_svbcax_n_u32"),
            (test_aarch64_sve2_svbcax_u64, "test_aarch64_sve2_svbcax_u64"),
            (test_aarch64_sve2_svbcax_n_u64, "test_aarch64_sve2_svbcax_n_u64"),
            (test_aarch64_sve2_svbdep_u8, "test_aarch64_sve2_svbdep_u8"),
            (test_aarch64_sve2_svbdep_n_u8, "test_aarch64_sve2_svbdep_n_u8"),
            (test_aarch64_sve2_svbdep_u16, "test_aarch64_sve2_svbdep_u16"),
            (test_aarch64_sve2_svbdep_n_u16, "test_aarch64_sve2_svbdep_n_u16"),
            (test_aarch64_sve2_svbdep_u32, "test_aarch64_sve2_svbdep_u32"),
            (test_aarch64_sve2_svbdep_n_u32, "test_aarch64_sve2_svbdep_n_u32"),
            (test_aarch64_sve2_svbdep_u64, "test_aarch64_sve2_svbdep_u64"),
            (test_aarch64_sve2_svbdep_n_u64, "test_aarch64_sve2_svbdep_n_u64"),
            (test_aarch64_sve2_svbext_u8, "test_aarch64_sve2_svbext_u8"),
            (test_aarch64_sve2_svbext_n_u8, "test_aarch64_sve2_svbext_n_u8"),
            (test_aarch64_sve2_svbext_u16, "test_aarch64_sve2_svbext_u16"),
            (test_aarch64_sve2_svbext_n_u16, "test_aarch64_sve2_svbext_n_u16"),
            (test_aarch64_sve2_svbext_u32, "test_aarch64_sve2_svbext_u32"),
            (test_aarch64_sve2_svbext_n_u32, "test_aarch64_sve2_svbext_n_u32"),
            (test_aarch64_sve2_svbext_u64, "test_aarch64_sve2_svbext_u64"),
            (test_aarch64_sve2_svbext_n_u64, "test_aarch64_sve2_svbext_n_u64"),
            (test_aarch64_sve2_svbgrp_u8, "test_aarch64_sve2_svbgrp_u8"),
            (test_aarch64_sve2_svbgrp_n_u8, "test_aarch64_sve2_svbgrp_n_u8"),
            (test_aarch64_sve2_svbgrp_u16, "test_aarch64_sve2_svbgrp_u16"),
            (test_aarch64_sve2_svbgrp_n_u16, "test_aarch64_sve2_svbgrp_n_u16"),
            (test_aarch64_sve2_svbgrp_u32, "test_aarch64_sve2_svbgrp_u32"),
            (test_aarch64_sve2_svbgrp_n_u32, "test_aarch64_sve2_svbgrp_n_u32"),
            (test_aarch64_sve2_svbgrp_u64, "test_aarch64_sve2_svbgrp_u64"),
            (test_aarch64_sve2_svbgrp_n_u64, "test_aarch64_sve2_svbgrp_n_u64"),
            (test_aarch64_sve2_svbsl1n_s8, "test_aarch64_sve2_svbsl1n_s8"),
            (test_aarch64_sve2_svbsl1n_n_s8, "test_aarch64_sve2_svbsl1n_n_s8"),
            (test_aarch64_sve2_svbsl1n_s16, "test_aarch64_sve2_svbsl1n_s16"),
            (test_aarch64_sve2_svbsl1n_n_s16, "test_aarch64_sve2_svbsl1n_n_s16"),
            (test_aarch64_sve2_svbsl1n_s32, "test_aarch64_sve2_svbsl1n_s32"),
            (test_aarch64_sve2_svbsl1n_n_s32, "test_aarch64_sve2_svbsl1n_n_s32"),
            (test_aarch64_sve2_svbsl1n_s64, "test_aarch64_sve2_svbsl1n_s64"),
            (test_aarch64_sve2_svbsl1n_n_s64, "test_aarch64_sve2_svbsl1n_n_s64"),
            (test_aarch64_sve2_svbsl1n_u8, "test_aarch64_sve2_svbsl1n_u8"),
            (test_aarch64_sve2_svbsl1n_n_u8, "test_aarch64_sve2_svbsl1n_n_u8"),
            (test_aarch64_sve2_svbsl1n_u16, "test_aarch64_sve2_svbsl1n_u16"),
            (test_aarch64_sve2_svbsl1n_n_u16, "test_aarch64_sve2_svbsl1n_n_u16"),
            (test_aarch64_sve2_svbsl1n_u32, "test_aarch64_sve2_svbsl1n_u32"),
            (test_aarch64_sve2_svbsl1n_n_u32, "test_aarch64_sve2_svbsl1n_n_u32"),
            (test_aarch64_sve2_svbsl1n_u64, "test_aarch64_sve2_svbsl1n_u64"),
            (test_aarch64_sve2_svbsl1n_n_u64, "test_aarch64_sve2_svbsl1n_n_u64"),
            (test_aarch64_sve2_svbsl2n_s8, "test_aarch64_sve2_svbsl2n_s8"),
            (test_aarch64_sve2_svbsl2n_n_s8, "test_aarch64_sve2_svbsl2n_n_s8"),
            (test_aarch64_sve2_svbsl2n_s16, "test_aarch64_sve2_svbsl2n_s16"),
            (test_aarch64_sve2_svbsl2n_n_s16, "test_aarch64_sve2_svbsl2n_n_s16"),
            (test_aarch64_sve2_svbsl2n_s32, "test_aarch64_sve2_svbsl2n_s32"),
            (test_aarch64_sve2_svbsl2n_n_s32, "test_aarch64_sve2_svbsl2n_n_s32"),
            (test_aarch64_sve2_svbsl2n_s64, "test_aarch64_sve2_svbsl2n_s64"),
            (test_aarch64_sve2_svbsl2n_n_s64, "test_aarch64_sve2_svbsl2n_n_s64"),
            (test_aarch64_sve2_svbsl2n_u8, "test_aarch64_sve2_svbsl2n_u8"),
            (test_aarch64_sve2_svbsl2n_n_u8, "test_aarch64_sve2_svbsl2n_n_u8"),
            (test_aarch64_sve2_svbsl2n_u16, "test_aarch64_sve2_svbsl2n_u16"),
            (test_aarch64_sve2_svbsl2n_n_u16, "test_aarch64_sve2_svbsl2n_n_u16"),
            (test_aarch64_sve2_svbsl2n_u32, "test_aarch64_sve2_svbsl2n_u32"),
            (test_aarch64_sve2_svbsl2n_n_u32, "test_aarch64_sve2_svbsl2n_n_u32"),
            (test_aarch64_sve2_svbsl2n_u64, "test_aarch64_sve2_svbsl2n_u64"),
            (test_aarch64_sve2_svbsl2n_n_u64, "test_aarch64_sve2_svbsl2n_n_u64"),
            (test_aarch64_sve2_svbsl_s8, "test_aarch64_sve2_svbsl_s8"),
            (test_aarch64_sve2_svbsl_n_s8, "test_aarch64_sve2_svbsl_n_s8"),
            (test_aarch64_sve2_svbsl_s16, "test_aarch64_sve2_svbsl_s16"),
            (test_aarch64_sve2_svbsl_n_s16, "test_aarch64_sve2_svbsl_n_s16"),
            (test_aarch64_sve2_svbsl_s32, "test_aarch64_sve2_svbsl_s32"),
            (test_aarch64_sve2_svbsl_n_s32, "test_aarch64_sve2_svbsl_n_s32"),
            (test_aarch64_sve2_svbsl_s64, "test_aarch64_sve2_svbsl_s64"),
            (test_aarch64_sve2_svbsl_n_s64, "test_aarch64_sve2_svbsl_n_s64"),
            (test_aarch64_sve2_svbsl_u8, "test_aarch64_sve2_svbsl_u8"),
            (test_aarch64_sve2_svbsl_n_u8, "test_aarch64_sve2_svbsl_n_u8"),
            (test_aarch64_sve2_svbsl_u16, "test_aarch64_sve2_svbsl_u16"),
            (test_aarch64_sve2_svbsl_n_u16, "test_aarch64_sve2_svbsl_n_u16"),
            (test_aarch64_sve2_svbsl_u32, "test_aarch64_sve2_svbsl_u32"),
            (test_aarch64_sve2_svbsl_n_u32, "test_aarch64_sve2_svbsl_n_u32"),
            (test_aarch64_sve2_svbsl_u64, "test_aarch64_sve2_svbsl_u64"),
            (test_aarch64_sve2_svbsl_n_u64, "test_aarch64_sve2_svbsl_n_u64"),
            (test_aarch64_sve2_svcadd_s8, "test_aarch64_sve2_svcadd_s8"),
            (
                test_aarch64_sve2_svcadd_s8_imm_270,
                "test_aarch64_sve2_svcadd_s8_imm_270",
            ),
            (test_aarch64_sve2_svcadd_s16, "test_aarch64_sve2_svcadd_s16"),
            (
                test_aarch64_sve2_svcadd_s16_imm_270,
                "test_aarch64_sve2_svcadd_s16_imm_270",
            ),
            (test_aarch64_sve2_svcadd_s32, "test_aarch64_sve2_svcadd_s32"),
            (
                test_aarch64_sve2_svcadd_s32_imm_270,
                "test_aarch64_sve2_svcadd_s32_imm_270",
            ),
            (test_aarch64_sve2_svcadd_s64, "test_aarch64_sve2_svcadd_s64"),
            (
                test_aarch64_sve2_svcadd_s64_imm_270,
                "test_aarch64_sve2_svcadd_s64_imm_270",
            ),
            (test_aarch64_sve2_svcadd_u8, "test_aarch64_sve2_svcadd_u8"),
            (
                test_aarch64_sve2_svcadd_u8_imm_270,
                "test_aarch64_sve2_svcadd_u8_imm_270",
            ),
            (test_aarch64_sve2_svcadd_u16, "test_aarch64_sve2_svcadd_u16"),
            (
                test_aarch64_sve2_svcadd_u16_imm_270,
                "test_aarch64_sve2_svcadd_u16_imm_270",
            ),
            (test_aarch64_sve2_svcadd_u32, "test_aarch64_sve2_svcadd_u32"),
            (
                test_aarch64_sve2_svcadd_u32_imm_270,
                "test_aarch64_sve2_svcadd_u32_imm_270",
            ),
            (test_aarch64_sve2_svcadd_u64, "test_aarch64_sve2_svcadd_u64"),
            (
                test_aarch64_sve2_svcadd_u64_imm_270,
                "test_aarch64_sve2_svcadd_u64_imm_270",
            ),
            (test_aarch64_sve2_svcdot_lane_s32, "test_aarch64_sve2_svcdot_lane_s32"),
            (test_aarch64_sve2_svcdot_lane_s64, "test_aarch64_sve2_svcdot_lane_s64"),
            (test_aarch64_sve2_svcdot_s32, "test_aarch64_sve2_svcdot_s32"),
            (
                test_aarch64_sve2_svcdot_s32_imm_270,
                "test_aarch64_sve2_svcdot_s32_imm_270",
            ),
            (test_aarch64_sve2_svcdot_s64, "test_aarch64_sve2_svcdot_s64"),
            (
                test_aarch64_sve2_svcdot_s64_imm_270,
                "test_aarch64_sve2_svcdot_s64_imm_270",
            ),
            (test_aarch64_sve2_svcmla_lane_s16, "test_aarch64_sve2_svcmla_lane_s16"),
            (test_aarch64_sve2_svcmla_lane_s32, "test_aarch64_sve2_svcmla_lane_s32"),
            (test_aarch64_sve2_svcmla_lane_u16, "test_aarch64_sve2_svcmla_lane_u16"),
            (test_aarch64_sve2_svcmla_lane_u32, "test_aarch64_sve2_svcmla_lane_u32"),
            (test_aarch64_sve2_svcmla_s8, "test_aarch64_sve2_svcmla_s8"),
            (
                test_aarch64_sve2_svcmla_s8_imm_270,
                "test_aarch64_sve2_svcmla_s8_imm_270",
            ),
            (test_aarch64_sve2_svcmla_s16, "test_aarch64_sve2_svcmla_s16"),
            (
                test_aarch64_sve2_svcmla_s16_imm_270,
                "test_aarch64_sve2_svcmla_s16_imm_270",
            ),
            (test_aarch64_sve2_svcmla_s32, "test_aarch64_sve2_svcmla_s32"),
            (
                test_aarch64_sve2_svcmla_s32_imm_270,
                "test_aarch64_sve2_svcmla_s32_imm_270",
            ),
            (test_aarch64_sve2_svcmla_s64, "test_aarch64_sve2_svcmla_s64"),
            (
                test_aarch64_sve2_svcmla_s64_imm_270,
                "test_aarch64_sve2_svcmla_s64_imm_270",
            ),
            (test_aarch64_sve2_svcmla_u8, "test_aarch64_sve2_svcmla_u8"),
            (
                test_aarch64_sve2_svcmla_u8_imm_270,
                "test_aarch64_sve2_svcmla_u8_imm_270",
            ),
            (test_aarch64_sve2_svcmla_u16, "test_aarch64_sve2_svcmla_u16"),
            (
                test_aarch64_sve2_svcmla_u16_imm_270,
                "test_aarch64_sve2_svcmla_u16_imm_270",
            ),
            (test_aarch64_sve2_svcmla_u32, "test_aarch64_sve2_svcmla_u32"),
            (
                test_aarch64_sve2_svcmla_u32_imm_270,
                "test_aarch64_sve2_svcmla_u32_imm_270",
            ),
            (test_aarch64_sve2_svcmla_u64, "test_aarch64_sve2_svcmla_u64"),
            (
                test_aarch64_sve2_svcmla_u64_imm_270,
                "test_aarch64_sve2_svcmla_u64_imm_270",
            ),
            (
                test_aarch64_sve2_svcvtlt_f64_f32_m,
                "test_aarch64_sve2_svcvtlt_f64_f32_m",
            ),
            (
                test_aarch64_sve2_svcvtlt_f64_f32_x,
                "test_aarch64_sve2_svcvtlt_f64_f32_x",
            ),
            (
                test_aarch64_sve2_svcvtnt_f32_f64_m,
                "test_aarch64_sve2_svcvtnt_f32_f64_m",
            ),
            (
                test_aarch64_sve2_svcvtnt_f32_f64_x,
                "test_aarch64_sve2_svcvtnt_f32_f64_x",
            ),
            (test_aarch64_sve2_svcvtx_f32_f64_m, "test_aarch64_sve2_svcvtx_f32_f64_m"),
            (test_aarch64_sve2_svcvtx_f32_f64_x, "test_aarch64_sve2_svcvtx_f32_f64_x"),
            (test_aarch64_sve2_svcvtx_f32_f64_z, "test_aarch64_sve2_svcvtx_f32_f64_z"),
            (
                test_aarch64_sve2_svcvtxnt_f32_f64_m,
                "test_aarch64_sve2_svcvtxnt_f32_f64_m",
            ),
            (
                test_aarch64_sve2_svcvtxnt_f32_f64_x,
                "test_aarch64_sve2_svcvtxnt_f32_f64_x",
            ),
            (test_aarch64_sve2_sveor3_s8, "test_aarch64_sve2_sveor3_s8"),
            (test_aarch64_sve2_sveor3_n_s8, "test_aarch64_sve2_sveor3_n_s8"),
            (test_aarch64_sve2_sveor3_s16, "test_aarch64_sve2_sveor3_s16"),
            (test_aarch64_sve2_sveor3_n_s16, "test_aarch64_sve2_sveor3_n_s16"),
            (test_aarch64_sve2_sveor3_s32, "test_aarch64_sve2_sveor3_s32"),
            (test_aarch64_sve2_sveor3_n_s32, "test_aarch64_sve2_sveor3_n_s32"),
            (test_aarch64_sve2_sveor3_s64, "test_aarch64_sve2_sveor3_s64"),
            (test_aarch64_sve2_sveor3_n_s64, "test_aarch64_sve2_sveor3_n_s64"),
            (test_aarch64_sve2_sveor3_u8, "test_aarch64_sve2_sveor3_u8"),
            (test_aarch64_sve2_sveor3_n_u8, "test_aarch64_sve2_sveor3_n_u8"),
            (test_aarch64_sve2_sveor3_u16, "test_aarch64_sve2_sveor3_u16"),
            (test_aarch64_sve2_sveor3_n_u16, "test_aarch64_sve2_sveor3_n_u16"),
            (test_aarch64_sve2_sveor3_u32, "test_aarch64_sve2_sveor3_u32"),
            (test_aarch64_sve2_sveor3_n_u32, "test_aarch64_sve2_sveor3_n_u32"),
            (test_aarch64_sve2_sveor3_u64, "test_aarch64_sve2_sveor3_u64"),
            (test_aarch64_sve2_sveor3_n_u64, "test_aarch64_sve2_sveor3_n_u64"),
            (test_aarch64_sve2_sveorbt_s8, "test_aarch64_sve2_sveorbt_s8"),
            (test_aarch64_sve2_sveorbt_n_s8, "test_aarch64_sve2_sveorbt_n_s8"),
            (test_aarch64_sve2_sveorbt_s16, "test_aarch64_sve2_sveorbt_s16"),
            (test_aarch64_sve2_sveorbt_n_s16, "test_aarch64_sve2_sveorbt_n_s16"),
            (test_aarch64_sve2_sveorbt_s32, "test_aarch64_sve2_sveorbt_s32"),
            (test_aarch64_sve2_sveorbt_n_s32, "test_aarch64_sve2_sveorbt_n_s32"),
            (test_aarch64_sve2_sveorbt_s64, "test_aarch64_sve2_sveorbt_s64"),
            (test_aarch64_sve2_sveorbt_n_s64, "test_aarch64_sve2_sveorbt_n_s64"),
            (test_aarch64_sve2_sveorbt_u8, "test_aarch64_sve2_sveorbt_u8"),
            (test_aarch64_sve2_sveorbt_n_u8, "test_aarch64_sve2_sveorbt_n_u8"),
            (test_aarch64_sve2_sveorbt_u16, "test_aarch64_sve2_sveorbt_u16"),
            (test_aarch64_sve2_sveorbt_n_u16, "test_aarch64_sve2_sveorbt_n_u16"),
            (test_aarch64_sve2_sveorbt_u32, "test_aarch64_sve2_sveorbt_u32"),
            (test_aarch64_sve2_sveorbt_n_u32, "test_aarch64_sve2_sveorbt_n_u32"),
            (test_aarch64_sve2_sveorbt_u64, "test_aarch64_sve2_sveorbt_u64"),
            (test_aarch64_sve2_sveorbt_n_u64, "test_aarch64_sve2_sveorbt_n_u64"),
            (test_aarch64_sve2_sveortb_s8, "test_aarch64_sve2_sveortb_s8"),
            (test_aarch64_sve2_sveortb_n_s8, "test_aarch64_sve2_sveortb_n_s8"),
            (test_aarch64_sve2_sveortb_s16, "test_aarch64_sve2_sveortb_s16"),
            (test_aarch64_sve2_sveortb_n_s16, "test_aarch64_sve2_sveortb_n_s16"),
            (test_aarch64_sve2_sveortb_s32, "test_aarch64_sve2_sveortb_s32"),
            (test_aarch64_sve2_sveortb_n_s32, "test_aarch64_sve2_sveortb_n_s32"),
            (test_aarch64_sve2_sveortb_s64, "test_aarch64_sve2_sveortb_s64"),
            (test_aarch64_sve2_sveortb_n_s64, "test_aarch64_sve2_sveortb_n_s64"),
            (test_aarch64_sve2_sveortb_u8, "test_aarch64_sve2_sveortb_u8"),
            (test_aarch64_sve2_sveortb_n_u8, "test_aarch64_sve2_sveortb_n_u8"),
            (test_aarch64_sve2_sveortb_u16, "test_aarch64_sve2_sveortb_u16"),
            (test_aarch64_sve2_sveortb_n_u16, "test_aarch64_sve2_sveortb_n_u16"),
            (test_aarch64_sve2_sveortb_u32, "test_aarch64_sve2_sveortb_u32"),
            (test_aarch64_sve2_sveortb_n_u32, "test_aarch64_sve2_sveortb_n_u32"),
            (test_aarch64_sve2_sveortb_u64, "test_aarch64_sve2_sveortb_u64"),
            (test_aarch64_sve2_sveortb_n_u64, "test_aarch64_sve2_sveortb_n_u64"),
            (test_aarch64_sve2_svhadd_s8_m, "test_aarch64_sve2_svhadd_s8_m"),
            (test_aarch64_sve2_svhadd_n_s8_m, "test_aarch64_sve2_svhadd_n_s8_m"),
            (test_aarch64_sve2_svhadd_s8_x, "test_aarch64_sve2_svhadd_s8_x"),
            (test_aarch64_sve2_svhadd_n_s8_x, "test_aarch64_sve2_svhadd_n_s8_x"),
            (test_aarch64_sve2_svhadd_s8_z, "test_aarch64_sve2_svhadd_s8_z"),
            (test_aarch64_sve2_svhadd_n_s8_z, "test_aarch64_sve2_svhadd_n_s8_z"),
            (test_aarch64_sve2_svhadd_s16_m, "test_aarch64_sve2_svhadd_s16_m"),
            (test_aarch64_sve2_svhadd_n_s16_m, "test_aarch64_sve2_svhadd_n_s16_m"),
            (test_aarch64_sve2_svhadd_s16_x, "test_aarch64_sve2_svhadd_s16_x"),
            (test_aarch64_sve2_svhadd_n_s16_x, "test_aarch64_sve2_svhadd_n_s16_x"),
            (test_aarch64_sve2_svhadd_s16_z, "test_aarch64_sve2_svhadd_s16_z"),
            (test_aarch64_sve2_svhadd_n_s16_z, "test_aarch64_sve2_svhadd_n_s16_z"),
            (test_aarch64_sve2_svhadd_s32_m, "test_aarch64_sve2_svhadd_s32_m"),
            (test_aarch64_sve2_svhadd_n_s32_m, "test_aarch64_sve2_svhadd_n_s32_m"),
            (test_aarch64_sve2_svhadd_s32_x, "test_aarch64_sve2_svhadd_s32_x"),
            (test_aarch64_sve2_svhadd_n_s32_x, "test_aarch64_sve2_svhadd_n_s32_x"),
            (test_aarch64_sve2_svhadd_s32_z, "test_aarch64_sve2_svhadd_s32_z"),
            (test_aarch64_sve2_svhadd_n_s32_z, "test_aarch64_sve2_svhadd_n_s32_z"),
            (test_aarch64_sve2_svhadd_s64_m, "test_aarch64_sve2_svhadd_s64_m"),
            (test_aarch64_sve2_svhadd_n_s64_m, "test_aarch64_sve2_svhadd_n_s64_m"),
            (test_aarch64_sve2_svhadd_s64_x, "test_aarch64_sve2_svhadd_s64_x"),
            (test_aarch64_sve2_svhadd_n_s64_x, "test_aarch64_sve2_svhadd_n_s64_x"),
            (test_aarch64_sve2_svhadd_s64_z, "test_aarch64_sve2_svhadd_s64_z"),
            (test_aarch64_sve2_svhadd_n_s64_z, "test_aarch64_sve2_svhadd_n_s64_z"),
            (test_aarch64_sve2_svhadd_u8_m, "test_aarch64_sve2_svhadd_u8_m"),
            (test_aarch64_sve2_svhadd_n_u8_m, "test_aarch64_sve2_svhadd_n_u8_m"),
            (test_aarch64_sve2_svhadd_u8_x, "test_aarch64_sve2_svhadd_u8_x"),
            (test_aarch64_sve2_svhadd_n_u8_x, "test_aarch64_sve2_svhadd_n_u8_x"),
            (test_aarch64_sve2_svhadd_u8_z, "test_aarch64_sve2_svhadd_u8_z"),
            (test_aarch64_sve2_svhadd_n_u8_z, "test_aarch64_sve2_svhadd_n_u8_z"),
            (test_aarch64_sve2_svhadd_u16_m, "test_aarch64_sve2_svhadd_u16_m"),
            (test_aarch64_sve2_svhadd_n_u16_m, "test_aarch64_sve2_svhadd_n_u16_m"),
            (test_aarch64_sve2_svhadd_u16_x, "test_aarch64_sve2_svhadd_u16_x"),
            (test_aarch64_sve2_svhadd_n_u16_x, "test_aarch64_sve2_svhadd_n_u16_x"),
            (test_aarch64_sve2_svhadd_u16_z, "test_aarch64_sve2_svhadd_u16_z"),
            (test_aarch64_sve2_svhadd_n_u16_z, "test_aarch64_sve2_svhadd_n_u16_z"),
            (test_aarch64_sve2_svhadd_u32_m, "test_aarch64_sve2_svhadd_u32_m"),
            (test_aarch64_sve2_svhadd_n_u32_m, "test_aarch64_sve2_svhadd_n_u32_m"),
            (test_aarch64_sve2_svhadd_u32_x, "test_aarch64_sve2_svhadd_u32_x"),
            (test_aarch64_sve2_svhadd_n_u32_x, "test_aarch64_sve2_svhadd_n_u32_x"),
            (test_aarch64_sve2_svhadd_u32_z, "test_aarch64_sve2_svhadd_u32_z"),
            (test_aarch64_sve2_svhadd_n_u32_z, "test_aarch64_sve2_svhadd_n_u32_z"),
            (test_aarch64_sve2_svhadd_u64_m, "test_aarch64_sve2_svhadd_u64_m"),
            (test_aarch64_sve2_svhadd_n_u64_m, "test_aarch64_sve2_svhadd_n_u64_m"),
            (test_aarch64_sve2_svhadd_u64_x, "test_aarch64_sve2_svhadd_u64_x"),
            (test_aarch64_sve2_svhadd_n_u64_x, "test_aarch64_sve2_svhadd_n_u64_x"),
            (test_aarch64_sve2_svhadd_u64_z, "test_aarch64_sve2_svhadd_u64_z"),
            (test_aarch64_sve2_svhadd_n_u64_z, "test_aarch64_sve2_svhadd_n_u64_z"),
            (test_aarch64_sve2_svhistcnt_s32_z, "test_aarch64_sve2_svhistcnt_s32_z"),
            (test_aarch64_sve2_svhistcnt_s64_z, "test_aarch64_sve2_svhistcnt_s64_z"),
            (test_aarch64_sve2_svhistcnt_u32_z, "test_aarch64_sve2_svhistcnt_u32_z"),
            (test_aarch64_sve2_svhistcnt_u64_z, "test_aarch64_sve2_svhistcnt_u64_z"),
            (test_aarch64_sve2_svhistseg_s8, "test_aarch64_sve2_svhistseg_s8"),
            (test_aarch64_sve2_svhistseg_u8, "test_aarch64_sve2_svhistseg_u8"),
            (test_aarch64_sve2_svhsub_s8_m, "test_aarch64_sve2_svhsub_s8_m"),
            (test_aarch64_sve2_svhsub_n_s8_m, "test_aarch64_sve2_svhsub_n_s8_m"),
            (test_aarch64_sve2_svhsub_s8_x, "test_aarch64_sve2_svhsub_s8_x"),
            (test_aarch64_sve2_svhsub_n_s8_x, "test_aarch64_sve2_svhsub_n_s8_x"),
            (test_aarch64_sve2_svhsub_s8_z, "test_aarch64_sve2_svhsub_s8_z"),
            (test_aarch64_sve2_svhsub_n_s8_z, "test_aarch64_sve2_svhsub_n_s8_z"),
            (test_aarch64_sve2_svhsub_s16_m, "test_aarch64_sve2_svhsub_s16_m"),
            (test_aarch64_sve2_svhsub_n_s16_m, "test_aarch64_sve2_svhsub_n_s16_m"),
            (test_aarch64_sve2_svhsub_s16_x, "test_aarch64_sve2_svhsub_s16_x"),
            (test_aarch64_sve2_svhsub_n_s16_x, "test_aarch64_sve2_svhsub_n_s16_x"),
            (test_aarch64_sve2_svhsub_s16_z, "test_aarch64_sve2_svhsub_s16_z"),
            (test_aarch64_sve2_svhsub_n_s16_z, "test_aarch64_sve2_svhsub_n_s16_z"),
            (test_aarch64_sve2_svhsub_s32_m, "test_aarch64_sve2_svhsub_s32_m"),
            (test_aarch64_sve2_svhsub_n_s32_m, "test_aarch64_sve2_svhsub_n_s32_m"),
            (test_aarch64_sve2_svhsub_s32_x, "test_aarch64_sve2_svhsub_s32_x"),
            (test_aarch64_sve2_svhsub_n_s32_x, "test_aarch64_sve2_svhsub_n_s32_x"),
            (test_aarch64_sve2_svhsub_s32_z, "test_aarch64_sve2_svhsub_s32_z"),
            (test_aarch64_sve2_svhsub_n_s32_z, "test_aarch64_sve2_svhsub_n_s32_z"),
            (test_aarch64_sve2_svhsub_s64_m, "test_aarch64_sve2_svhsub_s64_m"),
            (test_aarch64_sve2_svhsub_n_s64_m, "test_aarch64_sve2_svhsub_n_s64_m"),
            (test_aarch64_sve2_svhsub_s64_x, "test_aarch64_sve2_svhsub_s64_x"),
            (test_aarch64_sve2_svhsub_n_s64_x, "test_aarch64_sve2_svhsub_n_s64_x"),
            (test_aarch64_sve2_svhsub_s64_z, "test_aarch64_sve2_svhsub_s64_z"),
            (test_aarch64_sve2_svhsub_n_s64_z, "test_aarch64_sve2_svhsub_n_s64_z"),
            (test_aarch64_sve2_svhsub_u8_m, "test_aarch64_sve2_svhsub_u8_m"),
            (test_aarch64_sve2_svhsub_n_u8_m, "test_aarch64_sve2_svhsub_n_u8_m"),
            (test_aarch64_sve2_svhsub_u8_x, "test_aarch64_sve2_svhsub_u8_x"),
            (test_aarch64_sve2_svhsub_n_u8_x, "test_aarch64_sve2_svhsub_n_u8_x"),
            (test_aarch64_sve2_svhsub_u8_z, "test_aarch64_sve2_svhsub_u8_z"),
            (test_aarch64_sve2_svhsub_n_u8_z, "test_aarch64_sve2_svhsub_n_u8_z"),
            (test_aarch64_sve2_svhsub_u16_m, "test_aarch64_sve2_svhsub_u16_m"),
            (test_aarch64_sve2_svhsub_n_u16_m, "test_aarch64_sve2_svhsub_n_u16_m"),
            (test_aarch64_sve2_svhsub_u16_x, "test_aarch64_sve2_svhsub_u16_x"),
            (test_aarch64_sve2_svhsub_n_u16_x, "test_aarch64_sve2_svhsub_n_u16_x"),
            (test_aarch64_sve2_svhsub_u16_z, "test_aarch64_sve2_svhsub_u16_z"),
            (test_aarch64_sve2_svhsub_n_u16_z, "test_aarch64_sve2_svhsub_n_u16_z"),
            (test_aarch64_sve2_svhsub_u32_m, "test_aarch64_sve2_svhsub_u32_m"),
            (test_aarch64_sve2_svhsub_n_u32_m, "test_aarch64_sve2_svhsub_n_u32_m"),
            (test_aarch64_sve2_svhsub_u32_x, "test_aarch64_sve2_svhsub_u32_x"),
            (test_aarch64_sve2_svhsub_n_u32_x, "test_aarch64_sve2_svhsub_n_u32_x"),
            (test_aarch64_sve2_svhsub_u32_z, "test_aarch64_sve2_svhsub_u32_z"),
            (test_aarch64_sve2_svhsub_n_u32_z, "test_aarch64_sve2_svhsub_n_u32_z"),
            (test_aarch64_sve2_svhsub_u64_m, "test_aarch64_sve2_svhsub_u64_m"),
            (test_aarch64_sve2_svhsub_n_u64_m, "test_aarch64_sve2_svhsub_n_u64_m"),
            (test_aarch64_sve2_svhsub_u64_x, "test_aarch64_sve2_svhsub_u64_x"),
            (test_aarch64_sve2_svhsub_n_u64_x, "test_aarch64_sve2_svhsub_n_u64_x"),
            (test_aarch64_sve2_svhsub_u64_z, "test_aarch64_sve2_svhsub_u64_z"),
            (test_aarch64_sve2_svhsub_n_u64_z, "test_aarch64_sve2_svhsub_n_u64_z"),
            (test_aarch64_sve2_svhsubr_s8_m, "test_aarch64_sve2_svhsubr_s8_m"),
            (test_aarch64_sve2_svhsubr_n_s8_m, "test_aarch64_sve2_svhsubr_n_s8_m"),
            (test_aarch64_sve2_svhsubr_s8_x, "test_aarch64_sve2_svhsubr_s8_x"),
            (test_aarch64_sve2_svhsubr_n_s8_x, "test_aarch64_sve2_svhsubr_n_s8_x"),
            (test_aarch64_sve2_svhsubr_s8_z, "test_aarch64_sve2_svhsubr_s8_z"),
            (test_aarch64_sve2_svhsubr_n_s8_z, "test_aarch64_sve2_svhsubr_n_s8_z"),
            (test_aarch64_sve2_svhsubr_s16_m, "test_aarch64_sve2_svhsubr_s16_m"),
            (test_aarch64_sve2_svhsubr_n_s16_m, "test_aarch64_sve2_svhsubr_n_s16_m"),
            (test_aarch64_sve2_svhsubr_s16_x, "test_aarch64_sve2_svhsubr_s16_x"),
            (test_aarch64_sve2_svhsubr_n_s16_x, "test_aarch64_sve2_svhsubr_n_s16_x"),
            (test_aarch64_sve2_svhsubr_s16_z, "test_aarch64_sve2_svhsubr_s16_z"),
            (test_aarch64_sve2_svhsubr_n_s16_z, "test_aarch64_sve2_svhsubr_n_s16_z"),
            (test_aarch64_sve2_svhsubr_s32_m, "test_aarch64_sve2_svhsubr_s32_m"),
            (test_aarch64_sve2_svhsubr_n_s32_m, "test_aarch64_sve2_svhsubr_n_s32_m"),
            (test_aarch64_sve2_svhsubr_s32_x, "test_aarch64_sve2_svhsubr_s32_x"),
            (test_aarch64_sve2_svhsubr_n_s32_x, "test_aarch64_sve2_svhsubr_n_s32_x"),
            (test_aarch64_sve2_svhsubr_s32_z, "test_aarch64_sve2_svhsubr_s32_z"),
            (test_aarch64_sve2_svhsubr_n_s32_z, "test_aarch64_sve2_svhsubr_n_s32_z"),
            (test_aarch64_sve2_svhsubr_s64_m, "test_aarch64_sve2_svhsubr_s64_m"),
            (test_aarch64_sve2_svhsubr_n_s64_m, "test_aarch64_sve2_svhsubr_n_s64_m"),
            (test_aarch64_sve2_svhsubr_s64_x, "test_aarch64_sve2_svhsubr_s64_x"),
            (test_aarch64_sve2_svhsubr_n_s64_x, "test_aarch64_sve2_svhsubr_n_s64_x"),
            (test_aarch64_sve2_svhsubr_s64_z, "test_aarch64_sve2_svhsubr_s64_z"),
            (test_aarch64_sve2_svhsubr_n_s64_z, "test_aarch64_sve2_svhsubr_n_s64_z"),
            (test_aarch64_sve2_svhsubr_u8_m, "test_aarch64_sve2_svhsubr_u8_m"),
            (test_aarch64_sve2_svhsubr_n_u8_m, "test_aarch64_sve2_svhsubr_n_u8_m"),
            (test_aarch64_sve2_svhsubr_u8_x, "test_aarch64_sve2_svhsubr_u8_x"),
            (test_aarch64_sve2_svhsubr_n_u8_x, "test_aarch64_sve2_svhsubr_n_u8_x"),
            (test_aarch64_sve2_svhsubr_u8_z, "test_aarch64_sve2_svhsubr_u8_z"),
            (test_aarch64_sve2_svhsubr_n_u8_z, "test_aarch64_sve2_svhsubr_n_u8_z"),
            (test_aarch64_sve2_svhsubr_u16_m, "test_aarch64_sve2_svhsubr_u16_m"),
            (test_aarch64_sve2_svhsubr_n_u16_m, "test_aarch64_sve2_svhsubr_n_u16_m"),
            (test_aarch64_sve2_svhsubr_u16_x, "test_aarch64_sve2_svhsubr_u16_x"),
            (test_aarch64_sve2_svhsubr_n_u16_x, "test_aarch64_sve2_svhsubr_n_u16_x"),
            (test_aarch64_sve2_svhsubr_u16_z, "test_aarch64_sve2_svhsubr_u16_z"),
            (test_aarch64_sve2_svhsubr_n_u16_z, "test_aarch64_sve2_svhsubr_n_u16_z"),
            (test_aarch64_sve2_svhsubr_u32_m, "test_aarch64_sve2_svhsubr_u32_m"),
            (test_aarch64_sve2_svhsubr_n_u32_m, "test_aarch64_sve2_svhsubr_n_u32_m"),
            (test_aarch64_sve2_svhsubr_u32_x, "test_aarch64_sve2_svhsubr_u32_x"),
            (test_aarch64_sve2_svhsubr_n_u32_x, "test_aarch64_sve2_svhsubr_n_u32_x"),
            (test_aarch64_sve2_svhsubr_u32_z, "test_aarch64_sve2_svhsubr_u32_z"),
            (test_aarch64_sve2_svhsubr_n_u32_z, "test_aarch64_sve2_svhsubr_n_u32_z"),
            (test_aarch64_sve2_svhsubr_u64_m, "test_aarch64_sve2_svhsubr_u64_m"),
            (test_aarch64_sve2_svhsubr_n_u64_m, "test_aarch64_sve2_svhsubr_n_u64_m"),
            (test_aarch64_sve2_svhsubr_u64_x, "test_aarch64_sve2_svhsubr_u64_x"),
            (test_aarch64_sve2_svhsubr_n_u64_x, "test_aarch64_sve2_svhsubr_n_u64_x"),
            (test_aarch64_sve2_svhsubr_u64_z, "test_aarch64_sve2_svhsubr_u64_z"),
            (test_aarch64_sve2_svhsubr_n_u64_z, "test_aarch64_sve2_svhsubr_n_u64_z"),
            (test_aarch64_sve2_svlogb_f32_m, "test_aarch64_sve2_svlogb_f32_m"),
            (test_aarch64_sve2_svlogb_f32_x, "test_aarch64_sve2_svlogb_f32_x"),
            (test_aarch64_sve2_svlogb_f32_z, "test_aarch64_sve2_svlogb_f32_z"),
            (test_aarch64_sve2_svlogb_f64_m, "test_aarch64_sve2_svlogb_f64_m"),
            (test_aarch64_sve2_svlogb_f64_x, "test_aarch64_sve2_svlogb_f64_x"),
            (test_aarch64_sve2_svlogb_f64_z, "test_aarch64_sve2_svlogb_f64_z"),
            (test_aarch64_sve2_svmatch_s8, "test_aarch64_sve2_svmatch_s8"),
            (test_aarch64_sve2_svmatch_s16, "test_aarch64_sve2_svmatch_s16"),
            (test_aarch64_sve2_svmatch_u8, "test_aarch64_sve2_svmatch_u8"),
            (test_aarch64_sve2_svmatch_u16, "test_aarch64_sve2_svmatch_u16"),
            (test_aarch64_sve2_svmaxnmp_f32_m, "test_aarch64_sve2_svmaxnmp_f32_m"),
            (test_aarch64_sve2_svmaxnmp_f32_x, "test_aarch64_sve2_svmaxnmp_f32_x"),
            (test_aarch64_sve2_svmaxnmp_f64_m, "test_aarch64_sve2_svmaxnmp_f64_m"),
            (test_aarch64_sve2_svmaxnmp_f64_x, "test_aarch64_sve2_svmaxnmp_f64_x"),
            (test_aarch64_sve2_svmaxp_f32_m, "test_aarch64_sve2_svmaxp_f32_m"),
            (test_aarch64_sve2_svmaxp_f32_x, "test_aarch64_sve2_svmaxp_f32_x"),
            (test_aarch64_sve2_svmaxp_f64_m, "test_aarch64_sve2_svmaxp_f64_m"),
            (test_aarch64_sve2_svmaxp_f64_x, "test_aarch64_sve2_svmaxp_f64_x"),
            (test_aarch64_sve2_svmaxp_s8_m, "test_aarch64_sve2_svmaxp_s8_m"),
            (test_aarch64_sve2_svmaxp_s8_x, "test_aarch64_sve2_svmaxp_s8_x"),
            (test_aarch64_sve2_svmaxp_s16_m, "test_aarch64_sve2_svmaxp_s16_m"),
            (test_aarch64_sve2_svmaxp_s16_x, "test_aarch64_sve2_svmaxp_s16_x"),
            (test_aarch64_sve2_svmaxp_s32_m, "test_aarch64_sve2_svmaxp_s32_m"),
            (test_aarch64_sve2_svmaxp_s32_x, "test_aarch64_sve2_svmaxp_s32_x"),
            (test_aarch64_sve2_svmaxp_s64_m, "test_aarch64_sve2_svmaxp_s64_m"),
            (test_aarch64_sve2_svmaxp_s64_x, "test_aarch64_sve2_svmaxp_s64_x"),
            (test_aarch64_sve2_svmaxp_u8_m, "test_aarch64_sve2_svmaxp_u8_m"),
            (test_aarch64_sve2_svmaxp_u8_x, "test_aarch64_sve2_svmaxp_u8_x"),
            (test_aarch64_sve2_svmaxp_u16_m, "test_aarch64_sve2_svmaxp_u16_m"),
            (test_aarch64_sve2_svmaxp_u16_x, "test_aarch64_sve2_svmaxp_u16_x"),
            (test_aarch64_sve2_svmaxp_u32_m, "test_aarch64_sve2_svmaxp_u32_m"),
            (test_aarch64_sve2_svmaxp_u32_x, "test_aarch64_sve2_svmaxp_u32_x"),
            (test_aarch64_sve2_svmaxp_u64_m, "test_aarch64_sve2_svmaxp_u64_m"),
            (test_aarch64_sve2_svmaxp_u64_x, "test_aarch64_sve2_svmaxp_u64_x"),
            (test_aarch64_sve2_svminnmp_f32_m, "test_aarch64_sve2_svminnmp_f32_m"),
            (test_aarch64_sve2_svminnmp_f32_x, "test_aarch64_sve2_svminnmp_f32_x"),
            (test_aarch64_sve2_svminnmp_f64_m, "test_aarch64_sve2_svminnmp_f64_m"),
            (test_aarch64_sve2_svminnmp_f64_x, "test_aarch64_sve2_svminnmp_f64_x"),
            (test_aarch64_sve2_svminp_f32_m, "test_aarch64_sve2_svminp_f32_m"),
            (test_aarch64_sve2_svminp_f32_x, "test_aarch64_sve2_svminp_f32_x"),
            (test_aarch64_sve2_svminp_f64_m, "test_aarch64_sve2_svminp_f64_m"),
            (test_aarch64_sve2_svminp_f64_x, "test_aarch64_sve2_svminp_f64_x"),
            (test_aarch64_sve2_svminp_s8_m, "test_aarch64_sve2_svminp_s8_m"),
            (test_aarch64_sve2_svminp_s8_x, "test_aarch64_sve2_svminp_s8_x"),
            (test_aarch64_sve2_svminp_s16_m, "test_aarch64_sve2_svminp_s16_m"),
            (test_aarch64_sve2_svminp_s16_x, "test_aarch64_sve2_svminp_s16_x"),
            (test_aarch64_sve2_svminp_s32_m, "test_aarch64_sve2_svminp_s32_m"),
            (test_aarch64_sve2_svminp_s32_x, "test_aarch64_sve2_svminp_s32_x"),
            (test_aarch64_sve2_svminp_s64_m, "test_aarch64_sve2_svminp_s64_m"),
            (test_aarch64_sve2_svminp_s64_x, "test_aarch64_sve2_svminp_s64_x"),
            (test_aarch64_sve2_svminp_u8_m, "test_aarch64_sve2_svminp_u8_m"),
            (test_aarch64_sve2_svminp_u8_x, "test_aarch64_sve2_svminp_u8_x"),
            (test_aarch64_sve2_svminp_u16_m, "test_aarch64_sve2_svminp_u16_m"),
            (test_aarch64_sve2_svminp_u16_x, "test_aarch64_sve2_svminp_u16_x"),
            (test_aarch64_sve2_svminp_u32_m, "test_aarch64_sve2_svminp_u32_m"),
            (test_aarch64_sve2_svminp_u32_x, "test_aarch64_sve2_svminp_u32_x"),
            (test_aarch64_sve2_svminp_u64_m, "test_aarch64_sve2_svminp_u64_m"),
            (test_aarch64_sve2_svminp_u64_x, "test_aarch64_sve2_svminp_u64_x"),
            (test_aarch64_sve2_svmla_lane_s16, "test_aarch64_sve2_svmla_lane_s16"),
            (
                test_aarch64_sve2_svmla_lane_s16_imm_1,
                "test_aarch64_sve2_svmla_lane_s16_imm_1",
            ),
            (
                test_aarch64_sve2_svmla_lane_s16_imm_7,
                "test_aarch64_sve2_svmla_lane_s16_imm_7",
            ),
            (
                test_aarch64_sve2_svmla_lane_s16_imm_3,
                "test_aarch64_sve2_svmla_lane_s16_imm_3",
            ),
            (test_aarch64_sve2_svmla_lane_s32, "test_aarch64_sve2_svmla_lane_s32"),
            (
                test_aarch64_sve2_svmla_lane_s32_imm_1,
                "test_aarch64_sve2_svmla_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svmla_lane_s32_imm_3,
                "test_aarch64_sve2_svmla_lane_s32_imm_3",
            ),
            (test_aarch64_sve2_svmla_lane_s64, "test_aarch64_sve2_svmla_lane_s64"),
            (
                test_aarch64_sve2_svmla_lane_s64_imm_1,
                "test_aarch64_sve2_svmla_lane_s64_imm_1",
            ),
            (test_aarch64_sve2_svmla_lane_u16, "test_aarch64_sve2_svmla_lane_u16"),
            (
                test_aarch64_sve2_svmla_lane_u16_imm_1,
                "test_aarch64_sve2_svmla_lane_u16_imm_1",
            ),
            (
                test_aarch64_sve2_svmla_lane_u16_imm_7,
                "test_aarch64_sve2_svmla_lane_u16_imm_7",
            ),
            (
                test_aarch64_sve2_svmla_lane_u16_imm_3,
                "test_aarch64_sve2_svmla_lane_u16_imm_3",
            ),
            (test_aarch64_sve2_svmla_lane_u32, "test_aarch64_sve2_svmla_lane_u32"),
            (
                test_aarch64_sve2_svmla_lane_u32_imm_1,
                "test_aarch64_sve2_svmla_lane_u32_imm_1",
            ),
            (
                test_aarch64_sve2_svmla_lane_u32_imm_3,
                "test_aarch64_sve2_svmla_lane_u32_imm_3",
            ),
            (test_aarch64_sve2_svmla_lane_u64, "test_aarch64_sve2_svmla_lane_u64"),
            (
                test_aarch64_sve2_svmla_lane_u64_imm_1,
                "test_aarch64_sve2_svmla_lane_u64_imm_1",
            ),
            (test_aarch64_sve2_svmlalb_lane_s32, "test_aarch64_sve2_svmlalb_lane_s32"),
            (
                test_aarch64_sve2_svmlalb_lane_s32_imm_1,
                "test_aarch64_sve2_svmlalb_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svmlalb_lane_s32_imm_7,
                "test_aarch64_sve2_svmlalb_lane_s32_imm_7",
            ),
            (
                test_aarch64_sve2_svmlalb_lane_s32_imm_3,
                "test_aarch64_sve2_svmlalb_lane_s32_imm_3",
            ),
            (test_aarch64_sve2_svmlalb_lane_s64, "test_aarch64_sve2_svmlalb_lane_s64"),
            (
                test_aarch64_sve2_svmlalb_lane_s64_imm_1,
                "test_aarch64_sve2_svmlalb_lane_s64_imm_1",
            ),
            (
                test_aarch64_sve2_svmlalb_lane_s64_imm_3,
                "test_aarch64_sve2_svmlalb_lane_s64_imm_3",
            ),
            (test_aarch64_sve2_svmlalb_lane_u32, "test_aarch64_sve2_svmlalb_lane_u32"),
            (
                test_aarch64_sve2_svmlalb_lane_u32_imm_1,
                "test_aarch64_sve2_svmlalb_lane_u32_imm_1",
            ),
            (
                test_aarch64_sve2_svmlalb_lane_u32_imm_7,
                "test_aarch64_sve2_svmlalb_lane_u32_imm_7",
            ),
            (
                test_aarch64_sve2_svmlalb_lane_u32_imm_3,
                "test_aarch64_sve2_svmlalb_lane_u32_imm_3",
            ),
            (test_aarch64_sve2_svmlalb_lane_u64, "test_aarch64_sve2_svmlalb_lane_u64"),
            (
                test_aarch64_sve2_svmlalb_lane_u64_imm_1,
                "test_aarch64_sve2_svmlalb_lane_u64_imm_1",
            ),
            (
                test_aarch64_sve2_svmlalb_lane_u64_imm_3,
                "test_aarch64_sve2_svmlalb_lane_u64_imm_3",
            ),
            (test_aarch64_sve2_svmlalb_s16, "test_aarch64_sve2_svmlalb_s16"),
            (test_aarch64_sve2_svmlalb_n_s16, "test_aarch64_sve2_svmlalb_n_s16"),
            (test_aarch64_sve2_svmlalb_s32, "test_aarch64_sve2_svmlalb_s32"),
            (test_aarch64_sve2_svmlalb_n_s32, "test_aarch64_sve2_svmlalb_n_s32"),
            (test_aarch64_sve2_svmlalb_s64, "test_aarch64_sve2_svmlalb_s64"),
            (test_aarch64_sve2_svmlalb_n_s64, "test_aarch64_sve2_svmlalb_n_s64"),
            (test_aarch64_sve2_svmlalb_u16, "test_aarch64_sve2_svmlalb_u16"),
            (test_aarch64_sve2_svmlalb_n_u16, "test_aarch64_sve2_svmlalb_n_u16"),
            (test_aarch64_sve2_svmlalb_u32, "test_aarch64_sve2_svmlalb_u32"),
            (test_aarch64_sve2_svmlalb_n_u32, "test_aarch64_sve2_svmlalb_n_u32"),
            (test_aarch64_sve2_svmlalb_u64, "test_aarch64_sve2_svmlalb_u64"),
            (test_aarch64_sve2_svmlalb_n_u64, "test_aarch64_sve2_svmlalb_n_u64"),
            (test_aarch64_sve2_svmlalt_lane_s32, "test_aarch64_sve2_svmlalt_lane_s32"),
            (
                test_aarch64_sve2_svmlalt_lane_s32_imm_1,
                "test_aarch64_sve2_svmlalt_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svmlalt_lane_s32_imm_7,
                "test_aarch64_sve2_svmlalt_lane_s32_imm_7",
            ),
            (
                test_aarch64_sve2_svmlalt_lane_s32_imm_3,
                "test_aarch64_sve2_svmlalt_lane_s32_imm_3",
            ),
            (test_aarch64_sve2_svmlalt_lane_s64, "test_aarch64_sve2_svmlalt_lane_s64"),
            (
                test_aarch64_sve2_svmlalt_lane_s64_imm_1,
                "test_aarch64_sve2_svmlalt_lane_s64_imm_1",
            ),
            (
                test_aarch64_sve2_svmlalt_lane_s64_imm_3,
                "test_aarch64_sve2_svmlalt_lane_s64_imm_3",
            ),
            (test_aarch64_sve2_svmlalt_lane_u32, "test_aarch64_sve2_svmlalt_lane_u32"),
            (
                test_aarch64_sve2_svmlalt_lane_u32_imm_1,
                "test_aarch64_sve2_svmlalt_lane_u32_imm_1",
            ),
            (
                test_aarch64_sve2_svmlalt_lane_u32_imm_7,
                "test_aarch64_sve2_svmlalt_lane_u32_imm_7",
            ),
            (
                test_aarch64_sve2_svmlalt_lane_u32_imm_3,
                "test_aarch64_sve2_svmlalt_lane_u32_imm_3",
            ),
            (test_aarch64_sve2_svmlalt_lane_u64, "test_aarch64_sve2_svmlalt_lane_u64"),
            (
                test_aarch64_sve2_svmlalt_lane_u64_imm_1,
                "test_aarch64_sve2_svmlalt_lane_u64_imm_1",
            ),
            (
                test_aarch64_sve2_svmlalt_lane_u64_imm_3,
                "test_aarch64_sve2_svmlalt_lane_u64_imm_3",
            ),
            (test_aarch64_sve2_svmlalt_s16, "test_aarch64_sve2_svmlalt_s16"),
            (test_aarch64_sve2_svmlalt_n_s16, "test_aarch64_sve2_svmlalt_n_s16"),
            (test_aarch64_sve2_svmlalt_s32, "test_aarch64_sve2_svmlalt_s32"),
            (test_aarch64_sve2_svmlalt_n_s32, "test_aarch64_sve2_svmlalt_n_s32"),
            (test_aarch64_sve2_svmlalt_s64, "test_aarch64_sve2_svmlalt_s64"),
            (test_aarch64_sve2_svmlalt_n_s64, "test_aarch64_sve2_svmlalt_n_s64"),
            (test_aarch64_sve2_svmlalt_u16, "test_aarch64_sve2_svmlalt_u16"),
            (test_aarch64_sve2_svmlalt_n_u16, "test_aarch64_sve2_svmlalt_n_u16"),
            (test_aarch64_sve2_svmlalt_u32, "test_aarch64_sve2_svmlalt_u32"),
            (test_aarch64_sve2_svmlalt_n_u32, "test_aarch64_sve2_svmlalt_n_u32"),
            (test_aarch64_sve2_svmlalt_u64, "test_aarch64_sve2_svmlalt_u64"),
            (test_aarch64_sve2_svmlalt_n_u64, "test_aarch64_sve2_svmlalt_n_u64"),
            (test_aarch64_sve2_svmls_lane_s16, "test_aarch64_sve2_svmls_lane_s16"),
            (
                test_aarch64_sve2_svmls_lane_s16_imm_1,
                "test_aarch64_sve2_svmls_lane_s16_imm_1",
            ),
            (
                test_aarch64_sve2_svmls_lane_s16_imm_7,
                "test_aarch64_sve2_svmls_lane_s16_imm_7",
            ),
            (
                test_aarch64_sve2_svmls_lane_s16_imm_3,
                "test_aarch64_sve2_svmls_lane_s16_imm_3",
            ),
            (test_aarch64_sve2_svmls_lane_s32, "test_aarch64_sve2_svmls_lane_s32"),
            (
                test_aarch64_sve2_svmls_lane_s32_imm_1,
                "test_aarch64_sve2_svmls_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svmls_lane_s32_imm_3,
                "test_aarch64_sve2_svmls_lane_s32_imm_3",
            ),
            (test_aarch64_sve2_svmls_lane_s64, "test_aarch64_sve2_svmls_lane_s64"),
            (
                test_aarch64_sve2_svmls_lane_s64_imm_1,
                "test_aarch64_sve2_svmls_lane_s64_imm_1",
            ),
            (test_aarch64_sve2_svmls_lane_u16, "test_aarch64_sve2_svmls_lane_u16"),
            (
                test_aarch64_sve2_svmls_lane_u16_imm_1,
                "test_aarch64_sve2_svmls_lane_u16_imm_1",
            ),
            (
                test_aarch64_sve2_svmls_lane_u16_imm_7,
                "test_aarch64_sve2_svmls_lane_u16_imm_7",
            ),
            (
                test_aarch64_sve2_svmls_lane_u16_imm_3,
                "test_aarch64_sve2_svmls_lane_u16_imm_3",
            ),
            (test_aarch64_sve2_svmls_lane_u32, "test_aarch64_sve2_svmls_lane_u32"),
            (
                test_aarch64_sve2_svmls_lane_u32_imm_1,
                "test_aarch64_sve2_svmls_lane_u32_imm_1",
            ),
            (
                test_aarch64_sve2_svmls_lane_u32_imm_3,
                "test_aarch64_sve2_svmls_lane_u32_imm_3",
            ),
            (test_aarch64_sve2_svmls_lane_u64, "test_aarch64_sve2_svmls_lane_u64"),
            (
                test_aarch64_sve2_svmls_lane_u64_imm_1,
                "test_aarch64_sve2_svmls_lane_u64_imm_1",
            ),
            (test_aarch64_sve2_svmlslb_lane_s32, "test_aarch64_sve2_svmlslb_lane_s32"),
            (
                test_aarch64_sve2_svmlslb_lane_s32_imm_1,
                "test_aarch64_sve2_svmlslb_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svmlslb_lane_s32_imm_7,
                "test_aarch64_sve2_svmlslb_lane_s32_imm_7",
            ),
            (
                test_aarch64_sve2_svmlslb_lane_s32_imm_3,
                "test_aarch64_sve2_svmlslb_lane_s32_imm_3",
            ),
            (test_aarch64_sve2_svmlslb_lane_s64, "test_aarch64_sve2_svmlslb_lane_s64"),
            (
                test_aarch64_sve2_svmlslb_lane_s64_imm_1,
                "test_aarch64_sve2_svmlslb_lane_s64_imm_1",
            ),
            (
                test_aarch64_sve2_svmlslb_lane_s64_imm_3,
                "test_aarch64_sve2_svmlslb_lane_s64_imm_3",
            ),
            (test_aarch64_sve2_svmlslb_lane_u32, "test_aarch64_sve2_svmlslb_lane_u32"),
            (
                test_aarch64_sve2_svmlslb_lane_u32_imm_1,
                "test_aarch64_sve2_svmlslb_lane_u32_imm_1",
            ),
            (
                test_aarch64_sve2_svmlslb_lane_u32_imm_7,
                "test_aarch64_sve2_svmlslb_lane_u32_imm_7",
            ),
            (
                test_aarch64_sve2_svmlslb_lane_u32_imm_3,
                "test_aarch64_sve2_svmlslb_lane_u32_imm_3",
            ),
            (test_aarch64_sve2_svmlslb_lane_u64, "test_aarch64_sve2_svmlslb_lane_u64"),
            (
                test_aarch64_sve2_svmlslb_lane_u64_imm_1,
                "test_aarch64_sve2_svmlslb_lane_u64_imm_1",
            ),
            (
                test_aarch64_sve2_svmlslb_lane_u64_imm_3,
                "test_aarch64_sve2_svmlslb_lane_u64_imm_3",
            ),
            (test_aarch64_sve2_svmlslb_s16, "test_aarch64_sve2_svmlslb_s16"),
            (test_aarch64_sve2_svmlslb_n_s16, "test_aarch64_sve2_svmlslb_n_s16"),
            (test_aarch64_sve2_svmlslb_s32, "test_aarch64_sve2_svmlslb_s32"),
            (test_aarch64_sve2_svmlslb_n_s32, "test_aarch64_sve2_svmlslb_n_s32"),
            (test_aarch64_sve2_svmlslb_s64, "test_aarch64_sve2_svmlslb_s64"),
            (test_aarch64_sve2_svmlslb_n_s64, "test_aarch64_sve2_svmlslb_n_s64"),
            (test_aarch64_sve2_svmlslb_u16, "test_aarch64_sve2_svmlslb_u16"),
            (test_aarch64_sve2_svmlslb_n_u16, "test_aarch64_sve2_svmlslb_n_u16"),
            (test_aarch64_sve2_svmlslb_u32, "test_aarch64_sve2_svmlslb_u32"),
            (test_aarch64_sve2_svmlslb_n_u32, "test_aarch64_sve2_svmlslb_n_u32"),
            (test_aarch64_sve2_svmlslb_u64, "test_aarch64_sve2_svmlslb_u64"),
            (test_aarch64_sve2_svmlslb_n_u64, "test_aarch64_sve2_svmlslb_n_u64"),
            (test_aarch64_sve2_svmlslt_lane_s32, "test_aarch64_sve2_svmlslt_lane_s32"),
            (
                test_aarch64_sve2_svmlslt_lane_s32_imm_1,
                "test_aarch64_sve2_svmlslt_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svmlslt_lane_s32_imm_7,
                "test_aarch64_sve2_svmlslt_lane_s32_imm_7",
            ),
            (
                test_aarch64_sve2_svmlslt_lane_s32_imm_3,
                "test_aarch64_sve2_svmlslt_lane_s32_imm_3",
            ),
            (test_aarch64_sve2_svmlslt_lane_s64, "test_aarch64_sve2_svmlslt_lane_s64"),
            (
                test_aarch64_sve2_svmlslt_lane_s64_imm_1,
                "test_aarch64_sve2_svmlslt_lane_s64_imm_1",
            ),
            (
                test_aarch64_sve2_svmlslt_lane_s64_imm_3,
                "test_aarch64_sve2_svmlslt_lane_s64_imm_3",
            ),
            (test_aarch64_sve2_svmlslt_lane_u32, "test_aarch64_sve2_svmlslt_lane_u32"),
            (
                test_aarch64_sve2_svmlslt_lane_u32_imm_1,
                "test_aarch64_sve2_svmlslt_lane_u32_imm_1",
            ),
            (
                test_aarch64_sve2_svmlslt_lane_u32_imm_7,
                "test_aarch64_sve2_svmlslt_lane_u32_imm_7",
            ),
            (
                test_aarch64_sve2_svmlslt_lane_u32_imm_3,
                "test_aarch64_sve2_svmlslt_lane_u32_imm_3",
            ),
            (test_aarch64_sve2_svmlslt_lane_u64, "test_aarch64_sve2_svmlslt_lane_u64"),
            (
                test_aarch64_sve2_svmlslt_lane_u64_imm_1,
                "test_aarch64_sve2_svmlslt_lane_u64_imm_1",
            ),
            (
                test_aarch64_sve2_svmlslt_lane_u64_imm_3,
                "test_aarch64_sve2_svmlslt_lane_u64_imm_3",
            ),
            (test_aarch64_sve2_svmlslt_s16, "test_aarch64_sve2_svmlslt_s16"),
            (test_aarch64_sve2_svmlslt_n_s16, "test_aarch64_sve2_svmlslt_n_s16"),
            (test_aarch64_sve2_svmlslt_s32, "test_aarch64_sve2_svmlslt_s32"),
            (test_aarch64_sve2_svmlslt_n_s32, "test_aarch64_sve2_svmlslt_n_s32"),
            (test_aarch64_sve2_svmlslt_s64, "test_aarch64_sve2_svmlslt_s64"),
            (test_aarch64_sve2_svmlslt_n_s64, "test_aarch64_sve2_svmlslt_n_s64"),
            (test_aarch64_sve2_svmlslt_u16, "test_aarch64_sve2_svmlslt_u16"),
            (test_aarch64_sve2_svmlslt_n_u16, "test_aarch64_sve2_svmlslt_n_u16"),
            (test_aarch64_sve2_svmlslt_u32, "test_aarch64_sve2_svmlslt_u32"),
            (test_aarch64_sve2_svmlslt_n_u32, "test_aarch64_sve2_svmlslt_n_u32"),
            (test_aarch64_sve2_svmlslt_u64, "test_aarch64_sve2_svmlslt_u64"),
            (test_aarch64_sve2_svmlslt_n_u64, "test_aarch64_sve2_svmlslt_n_u64"),
            (test_aarch64_sve2_svmovlb_s16, "test_aarch64_sve2_svmovlb_s16"),
            (test_aarch64_sve2_svmovlb_s32, "test_aarch64_sve2_svmovlb_s32"),
            (test_aarch64_sve2_svmovlb_s64, "test_aarch64_sve2_svmovlb_s64"),
            (test_aarch64_sve2_svmovlb_u16, "test_aarch64_sve2_svmovlb_u16"),
            (test_aarch64_sve2_svmovlb_u32, "test_aarch64_sve2_svmovlb_u32"),
            (test_aarch64_sve2_svmovlb_u64, "test_aarch64_sve2_svmovlb_u64"),
            (test_aarch64_sve2_svmovlt_s16, "test_aarch64_sve2_svmovlt_s16"),
            (test_aarch64_sve2_svmovlt_s32, "test_aarch64_sve2_svmovlt_s32"),
            (test_aarch64_sve2_svmovlt_s64, "test_aarch64_sve2_svmovlt_s64"),
            (test_aarch64_sve2_svmovlt_u16, "test_aarch64_sve2_svmovlt_u16"),
            (test_aarch64_sve2_svmovlt_u32, "test_aarch64_sve2_svmovlt_u32"),
            (test_aarch64_sve2_svmovlt_u64, "test_aarch64_sve2_svmovlt_u64"),
            (test_aarch64_sve2_svmul_lane_f32, "test_aarch64_sve2_svmul_lane_f32"),
            (
                test_aarch64_sve2_svmul_lane_f32_imm_1,
                "test_aarch64_sve2_svmul_lane_f32_imm_1",
            ),
            (
                test_aarch64_sve2_svmul_lane_f32_imm_3,
                "test_aarch64_sve2_svmul_lane_f32_imm_3",
            ),
            (test_aarch64_sve2_svmul_lane_f64, "test_aarch64_sve2_svmul_lane_f64"),
            (
                test_aarch64_sve2_svmul_lane_f64_imm_1,
                "test_aarch64_sve2_svmul_lane_f64_imm_1",
            ),
            (test_aarch64_sve2_svmul_lane_s16, "test_aarch64_sve2_svmul_lane_s16"),
            (
                test_aarch64_sve2_svmul_lane_s16_imm_1,
                "test_aarch64_sve2_svmul_lane_s16_imm_1",
            ),
            (
                test_aarch64_sve2_svmul_lane_s16_imm_7,
                "test_aarch64_sve2_svmul_lane_s16_imm_7",
            ),
            (
                test_aarch64_sve2_svmul_lane_s16_imm_3,
                "test_aarch64_sve2_svmul_lane_s16_imm_3",
            ),
            (test_aarch64_sve2_svmul_lane_s32, "test_aarch64_sve2_svmul_lane_s32"),
            (
                test_aarch64_sve2_svmul_lane_s32_imm_1,
                "test_aarch64_sve2_svmul_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svmul_lane_s32_imm_3,
                "test_aarch64_sve2_svmul_lane_s32_imm_3",
            ),
            (test_aarch64_sve2_svmul_lane_s64, "test_aarch64_sve2_svmul_lane_s64"),
            (
                test_aarch64_sve2_svmul_lane_s64_imm_1,
                "test_aarch64_sve2_svmul_lane_s64_imm_1",
            ),
            (test_aarch64_sve2_svmul_lane_u16, "test_aarch64_sve2_svmul_lane_u16"),
            (
                test_aarch64_sve2_svmul_lane_u16_imm_1,
                "test_aarch64_sve2_svmul_lane_u16_imm_1",
            ),
            (
                test_aarch64_sve2_svmul_lane_u16_imm_7,
                "test_aarch64_sve2_svmul_lane_u16_imm_7",
            ),
            (
                test_aarch64_sve2_svmul_lane_u16_imm_3,
                "test_aarch64_sve2_svmul_lane_u16_imm_3",
            ),
            (test_aarch64_sve2_svmul_lane_u32, "test_aarch64_sve2_svmul_lane_u32"),
            (
                test_aarch64_sve2_svmul_lane_u32_imm_1,
                "test_aarch64_sve2_svmul_lane_u32_imm_1",
            ),
            (
                test_aarch64_sve2_svmul_lane_u32_imm_3,
                "test_aarch64_sve2_svmul_lane_u32_imm_3",
            ),
            (test_aarch64_sve2_svmul_lane_u64, "test_aarch64_sve2_svmul_lane_u64"),
            (
                test_aarch64_sve2_svmul_lane_u64_imm_1,
                "test_aarch64_sve2_svmul_lane_u64_imm_1",
            ),
            (test_aarch64_sve2_svmullb_lane_s32, "test_aarch64_sve2_svmullb_lane_s32"),
            (
                test_aarch64_sve2_svmullb_lane_s32_imm_1,
                "test_aarch64_sve2_svmullb_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svmullb_lane_s32_imm_7,
                "test_aarch64_sve2_svmullb_lane_s32_imm_7",
            ),
            (
                test_aarch64_sve2_svmullb_lane_s32_imm_3,
                "test_aarch64_sve2_svmullb_lane_s32_imm_3",
            ),
            (test_aarch64_sve2_svmullb_lane_s64, "test_aarch64_sve2_svmullb_lane_s64"),
            (
                test_aarch64_sve2_svmullb_lane_s64_imm_1,
                "test_aarch64_sve2_svmullb_lane_s64_imm_1",
            ),
            (
                test_aarch64_sve2_svmullb_lane_s64_imm_3,
                "test_aarch64_sve2_svmullb_lane_s64_imm_3",
            ),
            (test_aarch64_sve2_svmullb_lane_u32, "test_aarch64_sve2_svmullb_lane_u32"),
            (
                test_aarch64_sve2_svmullb_lane_u32_imm_1,
                "test_aarch64_sve2_svmullb_lane_u32_imm_1",
            ),
            (
                test_aarch64_sve2_svmullb_lane_u32_imm_7,
                "test_aarch64_sve2_svmullb_lane_u32_imm_7",
            ),
            (
                test_aarch64_sve2_svmullb_lane_u32_imm_3,
                "test_aarch64_sve2_svmullb_lane_u32_imm_3",
            ),
            (test_aarch64_sve2_svmullb_lane_u64, "test_aarch64_sve2_svmullb_lane_u64"),
            (
                test_aarch64_sve2_svmullb_lane_u64_imm_1,
                "test_aarch64_sve2_svmullb_lane_u64_imm_1",
            ),
            (
                test_aarch64_sve2_svmullb_lane_u64_imm_3,
                "test_aarch64_sve2_svmullb_lane_u64_imm_3",
            ),
            (test_aarch64_sve2_svmullb_s16, "test_aarch64_sve2_svmullb_s16"),
            (test_aarch64_sve2_svmullb_n_s16, "test_aarch64_sve2_svmullb_n_s16"),
            (test_aarch64_sve2_svmullb_s32, "test_aarch64_sve2_svmullb_s32"),
            (test_aarch64_sve2_svmullb_n_s32, "test_aarch64_sve2_svmullb_n_s32"),
            (test_aarch64_sve2_svmullb_s64, "test_aarch64_sve2_svmullb_s64"),
            (test_aarch64_sve2_svmullb_n_s64, "test_aarch64_sve2_svmullb_n_s64"),
            (test_aarch64_sve2_svmullb_u16, "test_aarch64_sve2_svmullb_u16"),
            (test_aarch64_sve2_svmullb_n_u16, "test_aarch64_sve2_svmullb_n_u16"),
            (test_aarch64_sve2_svmullb_u32, "test_aarch64_sve2_svmullb_u32"),
            (test_aarch64_sve2_svmullb_n_u32, "test_aarch64_sve2_svmullb_n_u32"),
            (test_aarch64_sve2_svmullb_u64, "test_aarch64_sve2_svmullb_u64"),
            (test_aarch64_sve2_svmullb_n_u64, "test_aarch64_sve2_svmullb_n_u64"),
            (test_aarch64_sve2_svmullt_lane_s32, "test_aarch64_sve2_svmullt_lane_s32"),
            (
                test_aarch64_sve2_svmullt_lane_s32_imm_1,
                "test_aarch64_sve2_svmullt_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svmullt_lane_s32_imm_7,
                "test_aarch64_sve2_svmullt_lane_s32_imm_7",
            ),
            (
                test_aarch64_sve2_svmullt_lane_s32_imm_3,
                "test_aarch64_sve2_svmullt_lane_s32_imm_3",
            ),
            (test_aarch64_sve2_svmullt_lane_s64, "test_aarch64_sve2_svmullt_lane_s64"),
            (
                test_aarch64_sve2_svmullt_lane_s64_imm_1,
                "test_aarch64_sve2_svmullt_lane_s64_imm_1",
            ),
            (
                test_aarch64_sve2_svmullt_lane_s64_imm_3,
                "test_aarch64_sve2_svmullt_lane_s64_imm_3",
            ),
            (test_aarch64_sve2_svmullt_lane_u32, "test_aarch64_sve2_svmullt_lane_u32"),
            (
                test_aarch64_sve2_svmullt_lane_u32_imm_1,
                "test_aarch64_sve2_svmullt_lane_u32_imm_1",
            ),
            (
                test_aarch64_sve2_svmullt_lane_u32_imm_7,
                "test_aarch64_sve2_svmullt_lane_u32_imm_7",
            ),
            (
                test_aarch64_sve2_svmullt_lane_u32_imm_3,
                "test_aarch64_sve2_svmullt_lane_u32_imm_3",
            ),
            (test_aarch64_sve2_svmullt_lane_u64, "test_aarch64_sve2_svmullt_lane_u64"),
            (
                test_aarch64_sve2_svmullt_lane_u64_imm_1,
                "test_aarch64_sve2_svmullt_lane_u64_imm_1",
            ),
            (
                test_aarch64_sve2_svmullt_lane_u64_imm_3,
                "test_aarch64_sve2_svmullt_lane_u64_imm_3",
            ),
            (test_aarch64_sve2_svmullt_s16, "test_aarch64_sve2_svmullt_s16"),
            (test_aarch64_sve2_svmullt_n_s16, "test_aarch64_sve2_svmullt_n_s16"),
            (test_aarch64_sve2_svmullt_s32, "test_aarch64_sve2_svmullt_s32"),
            (test_aarch64_sve2_svmullt_n_s32, "test_aarch64_sve2_svmullt_n_s32"),
            (test_aarch64_sve2_svmullt_s64, "test_aarch64_sve2_svmullt_s64"),
            (test_aarch64_sve2_svmullt_n_s64, "test_aarch64_sve2_svmullt_n_s64"),
            (test_aarch64_sve2_svmullt_u16, "test_aarch64_sve2_svmullt_u16"),
            (test_aarch64_sve2_svmullt_n_u16, "test_aarch64_sve2_svmullt_n_u16"),
            (test_aarch64_sve2_svmullt_u32, "test_aarch64_sve2_svmullt_u32"),
            (test_aarch64_sve2_svmullt_n_u32, "test_aarch64_sve2_svmullt_n_u32"),
            (test_aarch64_sve2_svmullt_u64, "test_aarch64_sve2_svmullt_u64"),
            (test_aarch64_sve2_svmullt_n_u64, "test_aarch64_sve2_svmullt_n_u64"),
            (test_aarch64_sve2_svnbsl_s8, "test_aarch64_sve2_svnbsl_s8"),
            (test_aarch64_sve2_svnbsl_n_s8, "test_aarch64_sve2_svnbsl_n_s8"),
            (test_aarch64_sve2_svnbsl_s16, "test_aarch64_sve2_svnbsl_s16"),
            (test_aarch64_sve2_svnbsl_n_s16, "test_aarch64_sve2_svnbsl_n_s16"),
            (test_aarch64_sve2_svnbsl_s32, "test_aarch64_sve2_svnbsl_s32"),
            (test_aarch64_sve2_svnbsl_n_s32, "test_aarch64_sve2_svnbsl_n_s32"),
            (test_aarch64_sve2_svnbsl_s64, "test_aarch64_sve2_svnbsl_s64"),
            (test_aarch64_sve2_svnbsl_n_s64, "test_aarch64_sve2_svnbsl_n_s64"),
            (test_aarch64_sve2_svnbsl_u8, "test_aarch64_sve2_svnbsl_u8"),
            (test_aarch64_sve2_svnbsl_n_u8, "test_aarch64_sve2_svnbsl_n_u8"),
            (test_aarch64_sve2_svnbsl_u16, "test_aarch64_sve2_svnbsl_u16"),
            (test_aarch64_sve2_svnbsl_n_u16, "test_aarch64_sve2_svnbsl_n_u16"),
            (test_aarch64_sve2_svnbsl_u32, "test_aarch64_sve2_svnbsl_u32"),
            (test_aarch64_sve2_svnbsl_n_u32, "test_aarch64_sve2_svnbsl_n_u32"),
            (test_aarch64_sve2_svnbsl_u64, "test_aarch64_sve2_svnbsl_u64"),
            (test_aarch64_sve2_svnbsl_n_u64, "test_aarch64_sve2_svnbsl_n_u64"),
            (test_aarch64_sve2_svnmatch_s8, "test_aarch64_sve2_svnmatch_s8"),
            (test_aarch64_sve2_svnmatch_s16, "test_aarch64_sve2_svnmatch_s16"),
            (test_aarch64_sve2_svnmatch_u8, "test_aarch64_sve2_svnmatch_u8"),
            (test_aarch64_sve2_svnmatch_u16, "test_aarch64_sve2_svnmatch_u16"),
            (test_aarch64_sve2_svpmul_u8, "test_aarch64_sve2_svpmul_u8"),
            (test_aarch64_sve2_svpmul_n_u8, "test_aarch64_sve2_svpmul_n_u8"),
            (test_aarch64_sve2_svpmullb_pair_u8, "test_aarch64_sve2_svpmullb_pair_u8"),
            (
                test_aarch64_sve2_svpmullb_pair_n_u8,
                "test_aarch64_sve2_svpmullb_pair_n_u8",
            ),
            (
                test_aarch64_sve2_svpmullb_pair_u32,
                "test_aarch64_sve2_svpmullb_pair_u32",
            ),
            (
                test_aarch64_sve2_svpmullb_pair_n_u32,
                "test_aarch64_sve2_svpmullb_pair_n_u32",
            ),
            (
                test_aarch64_sve2_svpmullb_pair_u64,
                "test_aarch64_sve2_svpmullb_pair_u64",
            ),
            (
                test_aarch64_sve2_svpmullb_pair_n_u64,
                "test_aarch64_sve2_svpmullb_pair_n_u64",
            ),
            (test_aarch64_sve2_svpmullb_u16, "test_aarch64_sve2_svpmullb_u16"),
            (test_aarch64_sve2_svpmullb_n_u16, "test_aarch64_sve2_svpmullb_n_u16"),
            (test_aarch64_sve2_svpmullb_u64, "test_aarch64_sve2_svpmullb_u64"),
            (test_aarch64_sve2_svpmullb_n_u64, "test_aarch64_sve2_svpmullb_n_u64"),
            (test_aarch64_sve2_svpmullt_pair_u8, "test_aarch64_sve2_svpmullt_pair_u8"),
            (
                test_aarch64_sve2_svpmullt_pair_n_u8,
                "test_aarch64_sve2_svpmullt_pair_n_u8",
            ),
            (
                test_aarch64_sve2_svpmullt_pair_u32,
                "test_aarch64_sve2_svpmullt_pair_u32",
            ),
            (
                test_aarch64_sve2_svpmullt_pair_n_u32,
                "test_aarch64_sve2_svpmullt_pair_n_u32",
            ),
            (
                test_aarch64_sve2_svpmullt_pair_u64,
                "test_aarch64_sve2_svpmullt_pair_u64",
            ),
            (
                test_aarch64_sve2_svpmullt_pair_n_u64,
                "test_aarch64_sve2_svpmullt_pair_n_u64",
            ),
            (test_aarch64_sve2_svpmullt_u16, "test_aarch64_sve2_svpmullt_u16"),
            (test_aarch64_sve2_svpmullt_n_u16, "test_aarch64_sve2_svpmullt_n_u16"),
            (test_aarch64_sve2_svpmullt_u64, "test_aarch64_sve2_svpmullt_u64"),
            (test_aarch64_sve2_svpmullt_n_u64, "test_aarch64_sve2_svpmullt_n_u64"),
            (test_aarch64_sve2_svqabs_s8_m, "test_aarch64_sve2_svqabs_s8_m"),
            (test_aarch64_sve2_svqabs_s8_x, "test_aarch64_sve2_svqabs_s8_x"),
            (test_aarch64_sve2_svqabs_s8_z, "test_aarch64_sve2_svqabs_s8_z"),
            (test_aarch64_sve2_svqabs_s16_m, "test_aarch64_sve2_svqabs_s16_m"),
            (test_aarch64_sve2_svqabs_s16_x, "test_aarch64_sve2_svqabs_s16_x"),
            (test_aarch64_sve2_svqabs_s16_z, "test_aarch64_sve2_svqabs_s16_z"),
            (test_aarch64_sve2_svqabs_s32_m, "test_aarch64_sve2_svqabs_s32_m"),
            (test_aarch64_sve2_svqabs_s32_x, "test_aarch64_sve2_svqabs_s32_x"),
            (test_aarch64_sve2_svqabs_s32_z, "test_aarch64_sve2_svqabs_s32_z"),
            (test_aarch64_sve2_svqabs_s64_m, "test_aarch64_sve2_svqabs_s64_m"),
            (test_aarch64_sve2_svqabs_s64_x, "test_aarch64_sve2_svqabs_s64_x"),
            (test_aarch64_sve2_svqabs_s64_z, "test_aarch64_sve2_svqabs_s64_z"),
            (test_aarch64_sve2_svqadd_s8_m, "test_aarch64_sve2_svqadd_s8_m"),
            (test_aarch64_sve2_svqadd_n_s8_m, "test_aarch64_sve2_svqadd_n_s8_m"),
            (test_aarch64_sve2_svqadd_s8_x, "test_aarch64_sve2_svqadd_s8_x"),
            (test_aarch64_sve2_svqadd_n_s8_x, "test_aarch64_sve2_svqadd_n_s8_x"),
            (test_aarch64_sve2_svqadd_s8_z, "test_aarch64_sve2_svqadd_s8_z"),
            (test_aarch64_sve2_svqadd_n_s8_z, "test_aarch64_sve2_svqadd_n_s8_z"),
            (test_aarch64_sve2_svqadd_s16_m, "test_aarch64_sve2_svqadd_s16_m"),
            (test_aarch64_sve2_svqadd_n_s16_m, "test_aarch64_sve2_svqadd_n_s16_m"),
            (test_aarch64_sve2_svqadd_s16_x, "test_aarch64_sve2_svqadd_s16_x"),
            (test_aarch64_sve2_svqadd_n_s16_x, "test_aarch64_sve2_svqadd_n_s16_x"),
            (test_aarch64_sve2_svqadd_s16_z, "test_aarch64_sve2_svqadd_s16_z"),
            (test_aarch64_sve2_svqadd_n_s16_z, "test_aarch64_sve2_svqadd_n_s16_z"),
            (test_aarch64_sve2_svqadd_s32_m, "test_aarch64_sve2_svqadd_s32_m"),
            (test_aarch64_sve2_svqadd_n_s32_m, "test_aarch64_sve2_svqadd_n_s32_m"),
            (test_aarch64_sve2_svqadd_s32_x, "test_aarch64_sve2_svqadd_s32_x"),
            (test_aarch64_sve2_svqadd_n_s32_x, "test_aarch64_sve2_svqadd_n_s32_x"),
            (test_aarch64_sve2_svqadd_s32_z, "test_aarch64_sve2_svqadd_s32_z"),
            (test_aarch64_sve2_svqadd_n_s32_z, "test_aarch64_sve2_svqadd_n_s32_z"),
            (test_aarch64_sve2_svqadd_s64_m, "test_aarch64_sve2_svqadd_s64_m"),
            (test_aarch64_sve2_svqadd_n_s64_m, "test_aarch64_sve2_svqadd_n_s64_m"),
            (test_aarch64_sve2_svqadd_s64_x, "test_aarch64_sve2_svqadd_s64_x"),
            (test_aarch64_sve2_svqadd_n_s64_x, "test_aarch64_sve2_svqadd_n_s64_x"),
            (test_aarch64_sve2_svqadd_s64_z, "test_aarch64_sve2_svqadd_s64_z"),
            (test_aarch64_sve2_svqadd_n_s64_z, "test_aarch64_sve2_svqadd_n_s64_z"),
            (test_aarch64_sve2_svqadd_u8_m, "test_aarch64_sve2_svqadd_u8_m"),
            (test_aarch64_sve2_svqadd_n_u8_m, "test_aarch64_sve2_svqadd_n_u8_m"),
            (test_aarch64_sve2_svqadd_u8_x, "test_aarch64_sve2_svqadd_u8_x"),
            (test_aarch64_sve2_svqadd_n_u8_x, "test_aarch64_sve2_svqadd_n_u8_x"),
            (test_aarch64_sve2_svqadd_u8_z, "test_aarch64_sve2_svqadd_u8_z"),
            (test_aarch64_sve2_svqadd_n_u8_z, "test_aarch64_sve2_svqadd_n_u8_z"),
            (test_aarch64_sve2_svqadd_u16_m, "test_aarch64_sve2_svqadd_u16_m"),
            (test_aarch64_sve2_svqadd_n_u16_m, "test_aarch64_sve2_svqadd_n_u16_m"),
            (test_aarch64_sve2_svqadd_u16_x, "test_aarch64_sve2_svqadd_u16_x"),
            (test_aarch64_sve2_svqadd_n_u16_x, "test_aarch64_sve2_svqadd_n_u16_x"),
            (test_aarch64_sve2_svqadd_u16_z, "test_aarch64_sve2_svqadd_u16_z"),
            (test_aarch64_sve2_svqadd_n_u16_z, "test_aarch64_sve2_svqadd_n_u16_z"),
            (test_aarch64_sve2_svqadd_u32_m, "test_aarch64_sve2_svqadd_u32_m"),
            (test_aarch64_sve2_svqadd_n_u32_m, "test_aarch64_sve2_svqadd_n_u32_m"),
            (test_aarch64_sve2_svqadd_u32_x, "test_aarch64_sve2_svqadd_u32_x"),
            (test_aarch64_sve2_svqadd_n_u32_x, "test_aarch64_sve2_svqadd_n_u32_x"),
            (test_aarch64_sve2_svqadd_u32_z, "test_aarch64_sve2_svqadd_u32_z"),
            (test_aarch64_sve2_svqadd_n_u32_z, "test_aarch64_sve2_svqadd_n_u32_z"),
            (test_aarch64_sve2_svqadd_u64_m, "test_aarch64_sve2_svqadd_u64_m"),
            (test_aarch64_sve2_svqadd_n_u64_m, "test_aarch64_sve2_svqadd_n_u64_m"),
            (test_aarch64_sve2_svqadd_u64_x, "test_aarch64_sve2_svqadd_u64_x"),
            (test_aarch64_sve2_svqadd_n_u64_x, "test_aarch64_sve2_svqadd_n_u64_x"),
            (test_aarch64_sve2_svqadd_u64_z, "test_aarch64_sve2_svqadd_u64_z"),
            (test_aarch64_sve2_svqadd_n_u64_z, "test_aarch64_sve2_svqadd_n_u64_z"),
            (test_aarch64_sve2_svqcadd_s8, "test_aarch64_sve2_svqcadd_s8"),
            (
                test_aarch64_sve2_svqcadd_s8_imm_270,
                "test_aarch64_sve2_svqcadd_s8_imm_270",
            ),
            (test_aarch64_sve2_svqcadd_s16, "test_aarch64_sve2_svqcadd_s16"),
            (
                test_aarch64_sve2_svqcadd_s16_imm_270,
                "test_aarch64_sve2_svqcadd_s16_imm_270",
            ),
            (test_aarch64_sve2_svqcadd_s32, "test_aarch64_sve2_svqcadd_s32"),
            (
                test_aarch64_sve2_svqcadd_s32_imm_270,
                "test_aarch64_sve2_svqcadd_s32_imm_270",
            ),
            (test_aarch64_sve2_svqcadd_s64, "test_aarch64_sve2_svqcadd_s64"),
            (
                test_aarch64_sve2_svqcadd_s64_imm_270,
                "test_aarch64_sve2_svqcadd_s64_imm_270",
            ),
            (
                test_aarch64_sve2_svqdmlalb_lane_s32,
                "test_aarch64_sve2_svqdmlalb_lane_s32",
            ),
            (
                test_aarch64_sve2_svqdmlalb_lane_s32_imm_1,
                "test_aarch64_sve2_svqdmlalb_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svqdmlalb_lane_s32_imm_7,
                "test_aarch64_sve2_svqdmlalb_lane_s32_imm_7",
            ),
            (
                test_aarch64_sve2_svqdmlalb_lane_s32_imm_3,
                "test_aarch64_sve2_svqdmlalb_lane_s32_imm_3",
            ),
            (
                test_aarch64_sve2_svqdmlalb_lane_s64,
                "test_aarch64_sve2_svqdmlalb_lane_s64",
            ),
            (
                test_aarch64_sve2_svqdmlalb_lane_s64_imm_1,
                "test_aarch64_sve2_svqdmlalb_lane_s64_imm_1",
            ),
            (
                test_aarch64_sve2_svqdmlalb_lane_s64_imm_3,
                "test_aarch64_sve2_svqdmlalb_lane_s64_imm_3",
            ),
            (test_aarch64_sve2_svqdmlalb_s16, "test_aarch64_sve2_svqdmlalb_s16"),
            (test_aarch64_sve2_svqdmlalb_n_s16, "test_aarch64_sve2_svqdmlalb_n_s16"),
            (test_aarch64_sve2_svqdmlalb_s32, "test_aarch64_sve2_svqdmlalb_s32"),
            (test_aarch64_sve2_svqdmlalb_n_s32, "test_aarch64_sve2_svqdmlalb_n_s32"),
            (test_aarch64_sve2_svqdmlalb_s64, "test_aarch64_sve2_svqdmlalb_s64"),
            (test_aarch64_sve2_svqdmlalb_n_s64, "test_aarch64_sve2_svqdmlalb_n_s64"),
            (test_aarch64_sve2_svqdmlalbt_s16, "test_aarch64_sve2_svqdmlalbt_s16"),
            (test_aarch64_sve2_svqdmlalbt_n_s16, "test_aarch64_sve2_svqdmlalbt_n_s16"),
            (test_aarch64_sve2_svqdmlalbt_s32, "test_aarch64_sve2_svqdmlalbt_s32"),
            (test_aarch64_sve2_svqdmlalbt_n_s32, "test_aarch64_sve2_svqdmlalbt_n_s32"),
            (test_aarch64_sve2_svqdmlalbt_s64, "test_aarch64_sve2_svqdmlalbt_s64"),
            (test_aarch64_sve2_svqdmlalbt_n_s64, "test_aarch64_sve2_svqdmlalbt_n_s64"),
            (
                test_aarch64_sve2_svqdmlalt_lane_s32,
                "test_aarch64_sve2_svqdmlalt_lane_s32",
            ),
            (
                test_aarch64_sve2_svqdmlalt_lane_s32_imm_1,
                "test_aarch64_sve2_svqdmlalt_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svqdmlalt_lane_s32_imm_7,
                "test_aarch64_sve2_svqdmlalt_lane_s32_imm_7",
            ),
            (
                test_aarch64_sve2_svqdmlalt_lane_s32_imm_3,
                "test_aarch64_sve2_svqdmlalt_lane_s32_imm_3",
            ),
            (
                test_aarch64_sve2_svqdmlalt_lane_s64,
                "test_aarch64_sve2_svqdmlalt_lane_s64",
            ),
            (
                test_aarch64_sve2_svqdmlalt_lane_s64_imm_1,
                "test_aarch64_sve2_svqdmlalt_lane_s64_imm_1",
            ),
            (
                test_aarch64_sve2_svqdmlalt_lane_s64_imm_3,
                "test_aarch64_sve2_svqdmlalt_lane_s64_imm_3",
            ),
            (test_aarch64_sve2_svqdmlalt_s16, "test_aarch64_sve2_svqdmlalt_s16"),
            (test_aarch64_sve2_svqdmlalt_n_s16, "test_aarch64_sve2_svqdmlalt_n_s16"),
            (test_aarch64_sve2_svqdmlalt_s32, "test_aarch64_sve2_svqdmlalt_s32"),
            (test_aarch64_sve2_svqdmlalt_n_s32, "test_aarch64_sve2_svqdmlalt_n_s32"),
            (test_aarch64_sve2_svqdmlalt_s64, "test_aarch64_sve2_svqdmlalt_s64"),
            (test_aarch64_sve2_svqdmlalt_n_s64, "test_aarch64_sve2_svqdmlalt_n_s64"),
            (
                test_aarch64_sve2_svqdmlslb_lane_s32,
                "test_aarch64_sve2_svqdmlslb_lane_s32",
            ),
            (
                test_aarch64_sve2_svqdmlslb_lane_s32_imm_1,
                "test_aarch64_sve2_svqdmlslb_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svqdmlslb_lane_s32_imm_7,
                "test_aarch64_sve2_svqdmlslb_lane_s32_imm_7",
            ),
            (
                test_aarch64_sve2_svqdmlslb_lane_s32_imm_3,
                "test_aarch64_sve2_svqdmlslb_lane_s32_imm_3",
            ),
            (
                test_aarch64_sve2_svqdmlslb_lane_s64,
                "test_aarch64_sve2_svqdmlslb_lane_s64",
            ),
            (
                test_aarch64_sve2_svqdmlslb_lane_s64_imm_1,
                "test_aarch64_sve2_svqdmlslb_lane_s64_imm_1",
            ),
            (
                test_aarch64_sve2_svqdmlslb_lane_s64_imm_3,
                "test_aarch64_sve2_svqdmlslb_lane_s64_imm_3",
            ),
            (test_aarch64_sve2_svqdmlslb_s16, "test_aarch64_sve2_svqdmlslb_s16"),
            (test_aarch64_sve2_svqdmlslb_n_s16, "test_aarch64_sve2_svqdmlslb_n_s16"),
            (test_aarch64_sve2_svqdmlslb_s32, "test_aarch64_sve2_svqdmlslb_s32"),
            (test_aarch64_sve2_svqdmlslb_n_s32, "test_aarch64_sve2_svqdmlslb_n_s32"),
            (test_aarch64_sve2_svqdmlslb_s64, "test_aarch64_sve2_svqdmlslb_s64"),
            (test_aarch64_sve2_svqdmlslb_n_s64, "test_aarch64_sve2_svqdmlslb_n_s64"),
            (test_aarch64_sve2_svqdmlslbt_s16, "test_aarch64_sve2_svqdmlslbt_s16"),
            (test_aarch64_sve2_svqdmlslbt_n_s16, "test_aarch64_sve2_svqdmlslbt_n_s16"),
            (test_aarch64_sve2_svqdmlslbt_s32, "test_aarch64_sve2_svqdmlslbt_s32"),
            (test_aarch64_sve2_svqdmlslbt_n_s32, "test_aarch64_sve2_svqdmlslbt_n_s32"),
            (test_aarch64_sve2_svqdmlslbt_s64, "test_aarch64_sve2_svqdmlslbt_s64"),
            (test_aarch64_sve2_svqdmlslbt_n_s64, "test_aarch64_sve2_svqdmlslbt_n_s64"),
            (
                test_aarch64_sve2_svqdmlslt_lane_s32,
                "test_aarch64_sve2_svqdmlslt_lane_s32",
            ),
            (
                test_aarch64_sve2_svqdmlslt_lane_s32_imm_1,
                "test_aarch64_sve2_svqdmlslt_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svqdmlslt_lane_s32_imm_7,
                "test_aarch64_sve2_svqdmlslt_lane_s32_imm_7",
            ),
            (
                test_aarch64_sve2_svqdmlslt_lane_s32_imm_3,
                "test_aarch64_sve2_svqdmlslt_lane_s32_imm_3",
            ),
            (
                test_aarch64_sve2_svqdmlslt_lane_s64,
                "test_aarch64_sve2_svqdmlslt_lane_s64",
            ),
            (
                test_aarch64_sve2_svqdmlslt_lane_s64_imm_1,
                "test_aarch64_sve2_svqdmlslt_lane_s64_imm_1",
            ),
            (
                test_aarch64_sve2_svqdmlslt_lane_s64_imm_3,
                "test_aarch64_sve2_svqdmlslt_lane_s64_imm_3",
            ),
            (test_aarch64_sve2_svqdmlslt_s16, "test_aarch64_sve2_svqdmlslt_s16"),
            (test_aarch64_sve2_svqdmlslt_n_s16, "test_aarch64_sve2_svqdmlslt_n_s16"),
            (test_aarch64_sve2_svqdmlslt_s32, "test_aarch64_sve2_svqdmlslt_s32"),
            (test_aarch64_sve2_svqdmlslt_n_s32, "test_aarch64_sve2_svqdmlslt_n_s32"),
            (test_aarch64_sve2_svqdmlslt_s64, "test_aarch64_sve2_svqdmlslt_s64"),
            (test_aarch64_sve2_svqdmlslt_n_s64, "test_aarch64_sve2_svqdmlslt_n_s64"),
            (
                test_aarch64_sve2_svqdmulh_lane_s16,
                "test_aarch64_sve2_svqdmulh_lane_s16",
            ),
            (
                test_aarch64_sve2_svqdmulh_lane_s16_imm_1,
                "test_aarch64_sve2_svqdmulh_lane_s16_imm_1",
            ),
            (
                test_aarch64_sve2_svqdmulh_lane_s16_imm_7,
                "test_aarch64_sve2_svqdmulh_lane_s16_imm_7",
            ),
            (
                test_aarch64_sve2_svqdmulh_lane_s16_imm_3,
                "test_aarch64_sve2_svqdmulh_lane_s16_imm_3",
            ),
            (
                test_aarch64_sve2_svqdmulh_lane_s32,
                "test_aarch64_sve2_svqdmulh_lane_s32",
            ),
            (
                test_aarch64_sve2_svqdmulh_lane_s32_imm_1,
                "test_aarch64_sve2_svqdmulh_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svqdmulh_lane_s32_imm_3,
                "test_aarch64_sve2_svqdmulh_lane_s32_imm_3",
            ),
            (
                test_aarch64_sve2_svqdmulh_lane_s64,
                "test_aarch64_sve2_svqdmulh_lane_s64",
            ),
            (
                test_aarch64_sve2_svqdmulh_lane_s64_imm_1,
                "test_aarch64_sve2_svqdmulh_lane_s64_imm_1",
            ),
            (test_aarch64_sve2_svqdmulh_s8, "test_aarch64_sve2_svqdmulh_s8"),
            (test_aarch64_sve2_svqdmulh_n_s8, "test_aarch64_sve2_svqdmulh_n_s8"),
            (test_aarch64_sve2_svqdmulh_s16, "test_aarch64_sve2_svqdmulh_s16"),
            (test_aarch64_sve2_svqdmulh_n_s16, "test_aarch64_sve2_svqdmulh_n_s16"),
            (test_aarch64_sve2_svqdmulh_s32, "test_aarch64_sve2_svqdmulh_s32"),
            (test_aarch64_sve2_svqdmulh_n_s32, "test_aarch64_sve2_svqdmulh_n_s32"),
            (test_aarch64_sve2_svqdmulh_s64, "test_aarch64_sve2_svqdmulh_s64"),
            (test_aarch64_sve2_svqdmulh_n_s64, "test_aarch64_sve2_svqdmulh_n_s64"),
            (
                test_aarch64_sve2_svqdmullb_lane_s32,
                "test_aarch64_sve2_svqdmullb_lane_s32",
            ),
            (
                test_aarch64_sve2_svqdmullb_lane_s32_imm_1,
                "test_aarch64_sve2_svqdmullb_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svqdmullb_lane_s32_imm_7,
                "test_aarch64_sve2_svqdmullb_lane_s32_imm_7",
            ),
            (
                test_aarch64_sve2_svqdmullb_lane_s32_imm_3,
                "test_aarch64_sve2_svqdmullb_lane_s32_imm_3",
            ),
            (
                test_aarch64_sve2_svqdmullb_lane_s64,
                "test_aarch64_sve2_svqdmullb_lane_s64",
            ),
            (
                test_aarch64_sve2_svqdmullb_lane_s64_imm_1,
                "test_aarch64_sve2_svqdmullb_lane_s64_imm_1",
            ),
            (
                test_aarch64_sve2_svqdmullb_lane_s64_imm_3,
                "test_aarch64_sve2_svqdmullb_lane_s64_imm_3",
            ),
            (test_aarch64_sve2_svqdmullb_s16, "test_aarch64_sve2_svqdmullb_s16"),
            (test_aarch64_sve2_svqdmullb_n_s16, "test_aarch64_sve2_svqdmullb_n_s16"),
            (test_aarch64_sve2_svqdmullb_s32, "test_aarch64_sve2_svqdmullb_s32"),
            (test_aarch64_sve2_svqdmullb_n_s32, "test_aarch64_sve2_svqdmullb_n_s32"),
            (test_aarch64_sve2_svqdmullb_s64, "test_aarch64_sve2_svqdmullb_s64"),
            (test_aarch64_sve2_svqdmullb_n_s64, "test_aarch64_sve2_svqdmullb_n_s64"),
            (
                test_aarch64_sve2_svqdmullt_lane_s32,
                "test_aarch64_sve2_svqdmullt_lane_s32",
            ),
            (
                test_aarch64_sve2_svqdmullt_lane_s32_imm_1,
                "test_aarch64_sve2_svqdmullt_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svqdmullt_lane_s32_imm_7,
                "test_aarch64_sve2_svqdmullt_lane_s32_imm_7",
            ),
            (
                test_aarch64_sve2_svqdmullt_lane_s32_imm_3,
                "test_aarch64_sve2_svqdmullt_lane_s32_imm_3",
            ),
            (
                test_aarch64_sve2_svqdmullt_lane_s64,
                "test_aarch64_sve2_svqdmullt_lane_s64",
            ),
            (
                test_aarch64_sve2_svqdmullt_lane_s64_imm_1,
                "test_aarch64_sve2_svqdmullt_lane_s64_imm_1",
            ),
            (
                test_aarch64_sve2_svqdmullt_lane_s64_imm_3,
                "test_aarch64_sve2_svqdmullt_lane_s64_imm_3",
            ),
            (test_aarch64_sve2_svqdmullt_s16, "test_aarch64_sve2_svqdmullt_s16"),
            (test_aarch64_sve2_svqdmullt_n_s16, "test_aarch64_sve2_svqdmullt_n_s16"),
            (test_aarch64_sve2_svqdmullt_s32, "test_aarch64_sve2_svqdmullt_s32"),
            (test_aarch64_sve2_svqdmullt_n_s32, "test_aarch64_sve2_svqdmullt_n_s32"),
            (test_aarch64_sve2_svqdmullt_s64, "test_aarch64_sve2_svqdmullt_s64"),
            (test_aarch64_sve2_svqdmullt_n_s64, "test_aarch64_sve2_svqdmullt_n_s64"),
            (test_aarch64_sve2_svqneg_s8_m, "test_aarch64_sve2_svqneg_s8_m"),
            (test_aarch64_sve2_svqneg_s8_x, "test_aarch64_sve2_svqneg_s8_x"),
            (test_aarch64_sve2_svqneg_s8_z, "test_aarch64_sve2_svqneg_s8_z"),
            (test_aarch64_sve2_svqneg_s16_m, "test_aarch64_sve2_svqneg_s16_m"),
            (test_aarch64_sve2_svqneg_s16_x, "test_aarch64_sve2_svqneg_s16_x"),
            (test_aarch64_sve2_svqneg_s16_z, "test_aarch64_sve2_svqneg_s16_z"),
            (test_aarch64_sve2_svqneg_s32_m, "test_aarch64_sve2_svqneg_s32_m"),
            (test_aarch64_sve2_svqneg_s32_x, "test_aarch64_sve2_svqneg_s32_x"),
            (test_aarch64_sve2_svqneg_s32_z, "test_aarch64_sve2_svqneg_s32_z"),
            (test_aarch64_sve2_svqneg_s64_m, "test_aarch64_sve2_svqneg_s64_m"),
            (test_aarch64_sve2_svqneg_s64_x, "test_aarch64_sve2_svqneg_s64_x"),
            (test_aarch64_sve2_svqneg_s64_z, "test_aarch64_sve2_svqneg_s64_z"),
            (
                test_aarch64_sve2_svqrdcmlah_lane_s16,
                "test_aarch64_sve2_svqrdcmlah_lane_s16",
            ),
            (
                test_aarch64_sve2_svqrdcmlah_lane_s32,
                "test_aarch64_sve2_svqrdcmlah_lane_s32",
            ),
            (test_aarch64_sve2_svqrdcmlah_s8, "test_aarch64_sve2_svqrdcmlah_s8"),
            (
                test_aarch64_sve2_svqrdcmlah_s8_imm_270,
                "test_aarch64_sve2_svqrdcmlah_s8_imm_270",
            ),
            (test_aarch64_sve2_svqrdcmlah_s16, "test_aarch64_sve2_svqrdcmlah_s16"),
            (
                test_aarch64_sve2_svqrdcmlah_s16_imm_270,
                "test_aarch64_sve2_svqrdcmlah_s16_imm_270",
            ),
            (test_aarch64_sve2_svqrdcmlah_s32, "test_aarch64_sve2_svqrdcmlah_s32"),
            (
                test_aarch64_sve2_svqrdcmlah_s32_imm_270,
                "test_aarch64_sve2_svqrdcmlah_s32_imm_270",
            ),
            (test_aarch64_sve2_svqrdcmlah_s64, "test_aarch64_sve2_svqrdcmlah_s64"),
            (
                test_aarch64_sve2_svqrdcmlah_s64_imm_270,
                "test_aarch64_sve2_svqrdcmlah_s64_imm_270",
            ),
            (
                test_aarch64_sve2_svqrdmlah_lane_s16,
                "test_aarch64_sve2_svqrdmlah_lane_s16",
            ),
            (
                test_aarch64_sve2_svqrdmlah_lane_s16_imm_1,
                "test_aarch64_sve2_svqrdmlah_lane_s16_imm_1",
            ),
            (
                test_aarch64_sve2_svqrdmlah_lane_s16_imm_7,
                "test_aarch64_sve2_svqrdmlah_lane_s16_imm_7",
            ),
            (
                test_aarch64_sve2_svqrdmlah_lane_s16_imm_3,
                "test_aarch64_sve2_svqrdmlah_lane_s16_imm_3",
            ),
            (
                test_aarch64_sve2_svqrdmlah_lane_s32,
                "test_aarch64_sve2_svqrdmlah_lane_s32",
            ),
            (
                test_aarch64_sve2_svqrdmlah_lane_s32_imm_1,
                "test_aarch64_sve2_svqrdmlah_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svqrdmlah_lane_s32_imm_3,
                "test_aarch64_sve2_svqrdmlah_lane_s32_imm_3",
            ),
            (
                test_aarch64_sve2_svqrdmlah_lane_s64,
                "test_aarch64_sve2_svqrdmlah_lane_s64",
            ),
            (
                test_aarch64_sve2_svqrdmlah_lane_s64_imm_1,
                "test_aarch64_sve2_svqrdmlah_lane_s64_imm_1",
            ),
            (test_aarch64_sve2_svqrdmlah_s8, "test_aarch64_sve2_svqrdmlah_s8"),
            (test_aarch64_sve2_svqrdmlah_n_s8, "test_aarch64_sve2_svqrdmlah_n_s8"),
            (test_aarch64_sve2_svqrdmlah_s16, "test_aarch64_sve2_svqrdmlah_s16"),
            (test_aarch64_sve2_svqrdmlah_n_s16, "test_aarch64_sve2_svqrdmlah_n_s16"),
            (test_aarch64_sve2_svqrdmlah_s32, "test_aarch64_sve2_svqrdmlah_s32"),
            (test_aarch64_sve2_svqrdmlah_n_s32, "test_aarch64_sve2_svqrdmlah_n_s32"),
            (test_aarch64_sve2_svqrdmlah_s64, "test_aarch64_sve2_svqrdmlah_s64"),
            (test_aarch64_sve2_svqrdmlah_n_s64, "test_aarch64_sve2_svqrdmlah_n_s64"),
            (
                test_aarch64_sve2_svqrdmlsh_lane_s16,
                "test_aarch64_sve2_svqrdmlsh_lane_s16",
            ),
            (
                test_aarch64_sve2_svqrdmlsh_lane_s16_imm_1,
                "test_aarch64_sve2_svqrdmlsh_lane_s16_imm_1",
            ),
            (
                test_aarch64_sve2_svqrdmlsh_lane_s16_imm_7,
                "test_aarch64_sve2_svqrdmlsh_lane_s16_imm_7",
            ),
            (
                test_aarch64_sve2_svqrdmlsh_lane_s16_imm_3,
                "test_aarch64_sve2_svqrdmlsh_lane_s16_imm_3",
            ),
            (
                test_aarch64_sve2_svqrdmlsh_lane_s32,
                "test_aarch64_sve2_svqrdmlsh_lane_s32",
            ),
            (
                test_aarch64_sve2_svqrdmlsh_lane_s32_imm_1,
                "test_aarch64_sve2_svqrdmlsh_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svqrdmlsh_lane_s32_imm_3,
                "test_aarch64_sve2_svqrdmlsh_lane_s32_imm_3",
            ),
            (
                test_aarch64_sve2_svqrdmlsh_lane_s64,
                "test_aarch64_sve2_svqrdmlsh_lane_s64",
            ),
            (
                test_aarch64_sve2_svqrdmlsh_lane_s64_imm_1,
                "test_aarch64_sve2_svqrdmlsh_lane_s64_imm_1",
            ),
            (test_aarch64_sve2_svqrdmlsh_s8, "test_aarch64_sve2_svqrdmlsh_s8"),
            (test_aarch64_sve2_svqrdmlsh_n_s8, "test_aarch64_sve2_svqrdmlsh_n_s8"),
            (test_aarch64_sve2_svqrdmlsh_s16, "test_aarch64_sve2_svqrdmlsh_s16"),
            (test_aarch64_sve2_svqrdmlsh_n_s16, "test_aarch64_sve2_svqrdmlsh_n_s16"),
            (test_aarch64_sve2_svqrdmlsh_s32, "test_aarch64_sve2_svqrdmlsh_s32"),
            (test_aarch64_sve2_svqrdmlsh_n_s32, "test_aarch64_sve2_svqrdmlsh_n_s32"),
            (test_aarch64_sve2_svqrdmlsh_s64, "test_aarch64_sve2_svqrdmlsh_s64"),
            (test_aarch64_sve2_svqrdmlsh_n_s64, "test_aarch64_sve2_svqrdmlsh_n_s64"),
            (
                test_aarch64_sve2_svqrdmulh_lane_s16,
                "test_aarch64_sve2_svqrdmulh_lane_s16",
            ),
            (
                test_aarch64_sve2_svqrdmulh_lane_s16_imm_1,
                "test_aarch64_sve2_svqrdmulh_lane_s16_imm_1",
            ),
            (
                test_aarch64_sve2_svqrdmulh_lane_s16_imm_7,
                "test_aarch64_sve2_svqrdmulh_lane_s16_imm_7",
            ),
            (
                test_aarch64_sve2_svqrdmulh_lane_s16_imm_3,
                "test_aarch64_sve2_svqrdmulh_lane_s16_imm_3",
            ),
            (
                test_aarch64_sve2_svqrdmulh_lane_s32,
                "test_aarch64_sve2_svqrdmulh_lane_s32",
            ),
            (
                test_aarch64_sve2_svqrdmulh_lane_s32_imm_1,
                "test_aarch64_sve2_svqrdmulh_lane_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svqrdmulh_lane_s32_imm_3,
                "test_aarch64_sve2_svqrdmulh_lane_s32_imm_3",
            ),
            (
                test_aarch64_sve2_svqrdmulh_lane_s64,
                "test_aarch64_sve2_svqrdmulh_lane_s64",
            ),
            (
                test_aarch64_sve2_svqrdmulh_lane_s64_imm_1,
                "test_aarch64_sve2_svqrdmulh_lane_s64_imm_1",
            ),
            (test_aarch64_sve2_svqrdmulh_s8, "test_aarch64_sve2_svqrdmulh_s8"),
            (test_aarch64_sve2_svqrdmulh_n_s8, "test_aarch64_sve2_svqrdmulh_n_s8"),
            (test_aarch64_sve2_svqrdmulh_s16, "test_aarch64_sve2_svqrdmulh_s16"),
            (test_aarch64_sve2_svqrdmulh_n_s16, "test_aarch64_sve2_svqrdmulh_n_s16"),
            (test_aarch64_sve2_svqrdmulh_s32, "test_aarch64_sve2_svqrdmulh_s32"),
            (test_aarch64_sve2_svqrdmulh_n_s32, "test_aarch64_sve2_svqrdmulh_n_s32"),
            (test_aarch64_sve2_svqrdmulh_s64, "test_aarch64_sve2_svqrdmulh_s64"),
            (test_aarch64_sve2_svqrdmulh_n_s64, "test_aarch64_sve2_svqrdmulh_n_s64"),
            (test_aarch64_sve2_svqrshl_s8_m, "test_aarch64_sve2_svqrshl_s8_m"),
            (test_aarch64_sve2_svqrshl_n_s8_m, "test_aarch64_sve2_svqrshl_n_s8_m"),
            (test_aarch64_sve2_svqrshl_s8_x, "test_aarch64_sve2_svqrshl_s8_x"),
            (test_aarch64_sve2_svqrshl_n_s8_x, "test_aarch64_sve2_svqrshl_n_s8_x"),
            (test_aarch64_sve2_svqrshl_s8_z, "test_aarch64_sve2_svqrshl_s8_z"),
            (test_aarch64_sve2_svqrshl_n_s8_z, "test_aarch64_sve2_svqrshl_n_s8_z"),
            (test_aarch64_sve2_svqrshl_s16_m, "test_aarch64_sve2_svqrshl_s16_m"),
            (test_aarch64_sve2_svqrshl_n_s16_m, "test_aarch64_sve2_svqrshl_n_s16_m"),
            (test_aarch64_sve2_svqrshl_s16_x, "test_aarch64_sve2_svqrshl_s16_x"),
            (test_aarch64_sve2_svqrshl_n_s16_x, "test_aarch64_sve2_svqrshl_n_s16_x"),
            (test_aarch64_sve2_svqrshl_s16_z, "test_aarch64_sve2_svqrshl_s16_z"),
            (test_aarch64_sve2_svqrshl_n_s16_z, "test_aarch64_sve2_svqrshl_n_s16_z"),
            (test_aarch64_sve2_svqrshl_s32_m, "test_aarch64_sve2_svqrshl_s32_m"),
            (test_aarch64_sve2_svqrshl_n_s32_m, "test_aarch64_sve2_svqrshl_n_s32_m"),
            (test_aarch64_sve2_svqrshl_s32_x, "test_aarch64_sve2_svqrshl_s32_x"),
            (test_aarch64_sve2_svqrshl_n_s32_x, "test_aarch64_sve2_svqrshl_n_s32_x"),
            (test_aarch64_sve2_svqrshl_s32_z, "test_aarch64_sve2_svqrshl_s32_z"),
            (test_aarch64_sve2_svqrshl_n_s32_z, "test_aarch64_sve2_svqrshl_n_s32_z"),
            (test_aarch64_sve2_svqrshl_s64_m, "test_aarch64_sve2_svqrshl_s64_m"),
            (test_aarch64_sve2_svqrshl_n_s64_m, "test_aarch64_sve2_svqrshl_n_s64_m"),
            (test_aarch64_sve2_svqrshl_s64_x, "test_aarch64_sve2_svqrshl_s64_x"),
            (test_aarch64_sve2_svqrshl_n_s64_x, "test_aarch64_sve2_svqrshl_n_s64_x"),
            (test_aarch64_sve2_svqrshl_s64_z, "test_aarch64_sve2_svqrshl_s64_z"),
            (test_aarch64_sve2_svqrshl_n_s64_z, "test_aarch64_sve2_svqrshl_n_s64_z"),
            (test_aarch64_sve2_svqrshl_u8_m, "test_aarch64_sve2_svqrshl_u8_m"),
            (test_aarch64_sve2_svqrshl_n_u8_m, "test_aarch64_sve2_svqrshl_n_u8_m"),
            (test_aarch64_sve2_svqrshl_u8_x, "test_aarch64_sve2_svqrshl_u8_x"),
            (test_aarch64_sve2_svqrshl_n_u8_x, "test_aarch64_sve2_svqrshl_n_u8_x"),
            (test_aarch64_sve2_svqrshl_u8_z, "test_aarch64_sve2_svqrshl_u8_z"),
            (test_aarch64_sve2_svqrshl_n_u8_z, "test_aarch64_sve2_svqrshl_n_u8_z"),
            (test_aarch64_sve2_svqrshl_u16_m, "test_aarch64_sve2_svqrshl_u16_m"),
            (test_aarch64_sve2_svqrshl_n_u16_m, "test_aarch64_sve2_svqrshl_n_u16_m"),
            (test_aarch64_sve2_svqrshl_u16_x, "test_aarch64_sve2_svqrshl_u16_x"),
            (test_aarch64_sve2_svqrshl_n_u16_x, "test_aarch64_sve2_svqrshl_n_u16_x"),
            (test_aarch64_sve2_svqrshl_u16_z, "test_aarch64_sve2_svqrshl_u16_z"),
            (test_aarch64_sve2_svqrshl_n_u16_z, "test_aarch64_sve2_svqrshl_n_u16_z"),
            (test_aarch64_sve2_svqrshl_u32_m, "test_aarch64_sve2_svqrshl_u32_m"),
            (test_aarch64_sve2_svqrshl_n_u32_m, "test_aarch64_sve2_svqrshl_n_u32_m"),
            (test_aarch64_sve2_svqrshl_u32_x, "test_aarch64_sve2_svqrshl_u32_x"),
            (test_aarch64_sve2_svqrshl_n_u32_x, "test_aarch64_sve2_svqrshl_n_u32_x"),
            (test_aarch64_sve2_svqrshl_u32_z, "test_aarch64_sve2_svqrshl_u32_z"),
            (test_aarch64_sve2_svqrshl_n_u32_z, "test_aarch64_sve2_svqrshl_n_u32_z"),
            (test_aarch64_sve2_svqrshl_u64_m, "test_aarch64_sve2_svqrshl_u64_m"),
            (test_aarch64_sve2_svqrshl_n_u64_m, "test_aarch64_sve2_svqrshl_n_u64_m"),
            (test_aarch64_sve2_svqrshl_u64_x, "test_aarch64_sve2_svqrshl_u64_x"),
            (test_aarch64_sve2_svqrshl_n_u64_x, "test_aarch64_sve2_svqrshl_n_u64_x"),
            (test_aarch64_sve2_svqrshl_u64_z, "test_aarch64_sve2_svqrshl_u64_z"),
            (test_aarch64_sve2_svqrshl_n_u64_z, "test_aarch64_sve2_svqrshl_n_u64_z"),
            (test_aarch64_sve2_svqrshrnb_n_s16, "test_aarch64_sve2_svqrshrnb_n_s16"),
            (
                test_aarch64_sve2_svqrshrnb_n_s16_imm_2,
                "test_aarch64_sve2_svqrshrnb_n_s16_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrnb_n_s16_imm_8,
                "test_aarch64_sve2_svqrshrnb_n_s16_imm_8",
            ),
            (
                test_aarch64_sve2_svqrshrnb_n_s16_imm_4,
                "test_aarch64_sve2_svqrshrnb_n_s16_imm_4",
            ),
            (test_aarch64_sve2_svqrshrnb_n_s32, "test_aarch64_sve2_svqrshrnb_n_s32"),
            (
                test_aarch64_sve2_svqrshrnb_n_s32_imm_2,
                "test_aarch64_sve2_svqrshrnb_n_s32_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrnb_n_s32_imm_16,
                "test_aarch64_sve2_svqrshrnb_n_s32_imm_16",
            ),
            (
                test_aarch64_sve2_svqrshrnb_n_s32_imm_8,
                "test_aarch64_sve2_svqrshrnb_n_s32_imm_8",
            ),
            (test_aarch64_sve2_svqrshrnb_n_s64, "test_aarch64_sve2_svqrshrnb_n_s64"),
            (
                test_aarch64_sve2_svqrshrnb_n_s64_imm_2,
                "test_aarch64_sve2_svqrshrnb_n_s64_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrnb_n_s64_imm_32,
                "test_aarch64_sve2_svqrshrnb_n_s64_imm_32",
            ),
            (
                test_aarch64_sve2_svqrshrnb_n_s64_imm_31,
                "test_aarch64_sve2_svqrshrnb_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svqrshrnb_n_s64_imm_16,
                "test_aarch64_sve2_svqrshrnb_n_s64_imm_16",
            ),
            (test_aarch64_sve2_svqrshrnb_n_u16, "test_aarch64_sve2_svqrshrnb_n_u16"),
            (
                test_aarch64_sve2_svqrshrnb_n_u16_imm_2,
                "test_aarch64_sve2_svqrshrnb_n_u16_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrnb_n_u16_imm_8,
                "test_aarch64_sve2_svqrshrnb_n_u16_imm_8",
            ),
            (
                test_aarch64_sve2_svqrshrnb_n_u16_imm_4,
                "test_aarch64_sve2_svqrshrnb_n_u16_imm_4",
            ),
            (test_aarch64_sve2_svqrshrnb_n_u32, "test_aarch64_sve2_svqrshrnb_n_u32"),
            (
                test_aarch64_sve2_svqrshrnb_n_u32_imm_2,
                "test_aarch64_sve2_svqrshrnb_n_u32_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrnb_n_u32_imm_16,
                "test_aarch64_sve2_svqrshrnb_n_u32_imm_16",
            ),
            (
                test_aarch64_sve2_svqrshrnb_n_u32_imm_8,
                "test_aarch64_sve2_svqrshrnb_n_u32_imm_8",
            ),
            (test_aarch64_sve2_svqrshrnb_n_u64, "test_aarch64_sve2_svqrshrnb_n_u64"),
            (
                test_aarch64_sve2_svqrshrnb_n_u64_imm_2,
                "test_aarch64_sve2_svqrshrnb_n_u64_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrnb_n_u64_imm_32,
                "test_aarch64_sve2_svqrshrnb_n_u64_imm_32",
            ),
            (
                test_aarch64_sve2_svqrshrnb_n_u64_imm_31,
                "test_aarch64_sve2_svqrshrnb_n_u64_imm_31",
            ),
            (
                test_aarch64_sve2_svqrshrnb_n_u64_imm_16,
                "test_aarch64_sve2_svqrshrnb_n_u64_imm_16",
            ),
            (test_aarch64_sve2_svqrshrnt_n_s16, "test_aarch64_sve2_svqrshrnt_n_s16"),
            (
                test_aarch64_sve2_svqrshrnt_n_s16_imm_2,
                "test_aarch64_sve2_svqrshrnt_n_s16_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrnt_n_s16_imm_8,
                "test_aarch64_sve2_svqrshrnt_n_s16_imm_8",
            ),
            (
                test_aarch64_sve2_svqrshrnt_n_s16_imm_4,
                "test_aarch64_sve2_svqrshrnt_n_s16_imm_4",
            ),
            (test_aarch64_sve2_svqrshrnt_n_s32, "test_aarch64_sve2_svqrshrnt_n_s32"),
            (
                test_aarch64_sve2_svqrshrnt_n_s32_imm_2,
                "test_aarch64_sve2_svqrshrnt_n_s32_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrnt_n_s32_imm_16,
                "test_aarch64_sve2_svqrshrnt_n_s32_imm_16",
            ),
            (
                test_aarch64_sve2_svqrshrnt_n_s32_imm_8,
                "test_aarch64_sve2_svqrshrnt_n_s32_imm_8",
            ),
            (test_aarch64_sve2_svqrshrnt_n_s64, "test_aarch64_sve2_svqrshrnt_n_s64"),
            (
                test_aarch64_sve2_svqrshrnt_n_s64_imm_2,
                "test_aarch64_sve2_svqrshrnt_n_s64_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrnt_n_s64_imm_32,
                "test_aarch64_sve2_svqrshrnt_n_s64_imm_32",
            ),
            (
                test_aarch64_sve2_svqrshrnt_n_s64_imm_31,
                "test_aarch64_sve2_svqrshrnt_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svqrshrnt_n_s64_imm_16,
                "test_aarch64_sve2_svqrshrnt_n_s64_imm_16",
            ),
            (test_aarch64_sve2_svqrshrnt_n_u16, "test_aarch64_sve2_svqrshrnt_n_u16"),
            (
                test_aarch64_sve2_svqrshrnt_n_u16_imm_2,
                "test_aarch64_sve2_svqrshrnt_n_u16_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrnt_n_u16_imm_8,
                "test_aarch64_sve2_svqrshrnt_n_u16_imm_8",
            ),
            (
                test_aarch64_sve2_svqrshrnt_n_u16_imm_4,
                "test_aarch64_sve2_svqrshrnt_n_u16_imm_4",
            ),
            (test_aarch64_sve2_svqrshrnt_n_u32, "test_aarch64_sve2_svqrshrnt_n_u32"),
            (
                test_aarch64_sve2_svqrshrnt_n_u32_imm_2,
                "test_aarch64_sve2_svqrshrnt_n_u32_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrnt_n_u32_imm_16,
                "test_aarch64_sve2_svqrshrnt_n_u32_imm_16",
            ),
            (
                test_aarch64_sve2_svqrshrnt_n_u32_imm_8,
                "test_aarch64_sve2_svqrshrnt_n_u32_imm_8",
            ),
            (test_aarch64_sve2_svqrshrnt_n_u64, "test_aarch64_sve2_svqrshrnt_n_u64"),
            (
                test_aarch64_sve2_svqrshrnt_n_u64_imm_2,
                "test_aarch64_sve2_svqrshrnt_n_u64_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrnt_n_u64_imm_32,
                "test_aarch64_sve2_svqrshrnt_n_u64_imm_32",
            ),
            (
                test_aarch64_sve2_svqrshrnt_n_u64_imm_31,
                "test_aarch64_sve2_svqrshrnt_n_u64_imm_31",
            ),
            (
                test_aarch64_sve2_svqrshrnt_n_u64_imm_16,
                "test_aarch64_sve2_svqrshrnt_n_u64_imm_16",
            ),
            (test_aarch64_sve2_svqrshrunb_n_s16, "test_aarch64_sve2_svqrshrunb_n_s16"),
            (
                test_aarch64_sve2_svqrshrunb_n_s16_imm_2,
                "test_aarch64_sve2_svqrshrunb_n_s16_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrunb_n_s16_imm_8,
                "test_aarch64_sve2_svqrshrunb_n_s16_imm_8",
            ),
            (
                test_aarch64_sve2_svqrshrunb_n_s16_imm_4,
                "test_aarch64_sve2_svqrshrunb_n_s16_imm_4",
            ),
            (test_aarch64_sve2_svqrshrunb_n_s32, "test_aarch64_sve2_svqrshrunb_n_s32"),
            (
                test_aarch64_sve2_svqrshrunb_n_s32_imm_2,
                "test_aarch64_sve2_svqrshrunb_n_s32_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrunb_n_s32_imm_16,
                "test_aarch64_sve2_svqrshrunb_n_s32_imm_16",
            ),
            (
                test_aarch64_sve2_svqrshrunb_n_s32_imm_8,
                "test_aarch64_sve2_svqrshrunb_n_s32_imm_8",
            ),
            (test_aarch64_sve2_svqrshrunb_n_s64, "test_aarch64_sve2_svqrshrunb_n_s64"),
            (
                test_aarch64_sve2_svqrshrunb_n_s64_imm_2,
                "test_aarch64_sve2_svqrshrunb_n_s64_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrunb_n_s64_imm_32,
                "test_aarch64_sve2_svqrshrunb_n_s64_imm_32",
            ),
            (
                test_aarch64_sve2_svqrshrunb_n_s64_imm_31,
                "test_aarch64_sve2_svqrshrunb_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svqrshrunb_n_s64_imm_16,
                "test_aarch64_sve2_svqrshrunb_n_s64_imm_16",
            ),
            (test_aarch64_sve2_svqrshrunt_n_s16, "test_aarch64_sve2_svqrshrunt_n_s16"),
            (
                test_aarch64_sve2_svqrshrunt_n_s16_imm_2,
                "test_aarch64_sve2_svqrshrunt_n_s16_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrunt_n_s16_imm_8,
                "test_aarch64_sve2_svqrshrunt_n_s16_imm_8",
            ),
            (
                test_aarch64_sve2_svqrshrunt_n_s16_imm_4,
                "test_aarch64_sve2_svqrshrunt_n_s16_imm_4",
            ),
            (test_aarch64_sve2_svqrshrunt_n_s32, "test_aarch64_sve2_svqrshrunt_n_s32"),
            (
                test_aarch64_sve2_svqrshrunt_n_s32_imm_2,
                "test_aarch64_sve2_svqrshrunt_n_s32_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrunt_n_s32_imm_16,
                "test_aarch64_sve2_svqrshrunt_n_s32_imm_16",
            ),
            (
                test_aarch64_sve2_svqrshrunt_n_s32_imm_8,
                "test_aarch64_sve2_svqrshrunt_n_s32_imm_8",
            ),
            (test_aarch64_sve2_svqrshrunt_n_s64, "test_aarch64_sve2_svqrshrunt_n_s64"),
            (
                test_aarch64_sve2_svqrshrunt_n_s64_imm_2,
                "test_aarch64_sve2_svqrshrunt_n_s64_imm_2",
            ),
            (
                test_aarch64_sve2_svqrshrunt_n_s64_imm_32,
                "test_aarch64_sve2_svqrshrunt_n_s64_imm_32",
            ),
            (
                test_aarch64_sve2_svqrshrunt_n_s64_imm_31,
                "test_aarch64_sve2_svqrshrunt_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svqrshrunt_n_s64_imm_16,
                "test_aarch64_sve2_svqrshrunt_n_s64_imm_16",
            ),
            (test_aarch64_sve2_svqshl_s8_m, "test_aarch64_sve2_svqshl_s8_m"),
            (test_aarch64_sve2_svqshl_n_s8_m, "test_aarch64_sve2_svqshl_n_s8_m"),
            (test_aarch64_sve2_svqshl_s8_x, "test_aarch64_sve2_svqshl_s8_x"),
            (test_aarch64_sve2_svqshl_n_s8_x, "test_aarch64_sve2_svqshl_n_s8_x"),
            (test_aarch64_sve2_svqshl_s8_z, "test_aarch64_sve2_svqshl_s8_z"),
            (test_aarch64_sve2_svqshl_n_s8_z, "test_aarch64_sve2_svqshl_n_s8_z"),
            (test_aarch64_sve2_svqshl_s16_m, "test_aarch64_sve2_svqshl_s16_m"),
            (test_aarch64_sve2_svqshl_n_s16_m, "test_aarch64_sve2_svqshl_n_s16_m"),
            (test_aarch64_sve2_svqshl_s16_x, "test_aarch64_sve2_svqshl_s16_x"),
            (test_aarch64_sve2_svqshl_n_s16_x, "test_aarch64_sve2_svqshl_n_s16_x"),
            (test_aarch64_sve2_svqshl_s16_z, "test_aarch64_sve2_svqshl_s16_z"),
            (test_aarch64_sve2_svqshl_n_s16_z, "test_aarch64_sve2_svqshl_n_s16_z"),
            (test_aarch64_sve2_svqshl_s32_m, "test_aarch64_sve2_svqshl_s32_m"),
            (test_aarch64_sve2_svqshl_n_s32_m, "test_aarch64_sve2_svqshl_n_s32_m"),
            (test_aarch64_sve2_svqshl_s32_x, "test_aarch64_sve2_svqshl_s32_x"),
            (test_aarch64_sve2_svqshl_n_s32_x, "test_aarch64_sve2_svqshl_n_s32_x"),
            (test_aarch64_sve2_svqshl_s32_z, "test_aarch64_sve2_svqshl_s32_z"),
            (test_aarch64_sve2_svqshl_n_s32_z, "test_aarch64_sve2_svqshl_n_s32_z"),
            (test_aarch64_sve2_svqshl_s64_m, "test_aarch64_sve2_svqshl_s64_m"),
            (test_aarch64_sve2_svqshl_n_s64_m, "test_aarch64_sve2_svqshl_n_s64_m"),
            (test_aarch64_sve2_svqshl_s64_x, "test_aarch64_sve2_svqshl_s64_x"),
            (test_aarch64_sve2_svqshl_n_s64_x, "test_aarch64_sve2_svqshl_n_s64_x"),
            (test_aarch64_sve2_svqshl_s64_z, "test_aarch64_sve2_svqshl_s64_z"),
            (test_aarch64_sve2_svqshl_n_s64_z, "test_aarch64_sve2_svqshl_n_s64_z"),
            (test_aarch64_sve2_svqshl_u8_m, "test_aarch64_sve2_svqshl_u8_m"),
            (test_aarch64_sve2_svqshl_n_u8_m, "test_aarch64_sve2_svqshl_n_u8_m"),
            (test_aarch64_sve2_svqshl_u8_x, "test_aarch64_sve2_svqshl_u8_x"),
            (test_aarch64_sve2_svqshl_n_u8_x, "test_aarch64_sve2_svqshl_n_u8_x"),
            (test_aarch64_sve2_svqshl_u8_z, "test_aarch64_sve2_svqshl_u8_z"),
            (test_aarch64_sve2_svqshl_n_u8_z, "test_aarch64_sve2_svqshl_n_u8_z"),
            (test_aarch64_sve2_svqshl_u16_m, "test_aarch64_sve2_svqshl_u16_m"),
            (test_aarch64_sve2_svqshl_n_u16_m, "test_aarch64_sve2_svqshl_n_u16_m"),
            (test_aarch64_sve2_svqshl_u16_x, "test_aarch64_sve2_svqshl_u16_x"),
            (test_aarch64_sve2_svqshl_n_u16_x, "test_aarch64_sve2_svqshl_n_u16_x"),
            (test_aarch64_sve2_svqshl_u16_z, "test_aarch64_sve2_svqshl_u16_z"),
            (test_aarch64_sve2_svqshl_n_u16_z, "test_aarch64_sve2_svqshl_n_u16_z"),
            (test_aarch64_sve2_svqshl_u32_m, "test_aarch64_sve2_svqshl_u32_m"),
            (test_aarch64_sve2_svqshl_n_u32_m, "test_aarch64_sve2_svqshl_n_u32_m"),
            (test_aarch64_sve2_svqshl_u32_x, "test_aarch64_sve2_svqshl_u32_x"),
            (test_aarch64_sve2_svqshl_n_u32_x, "test_aarch64_sve2_svqshl_n_u32_x"),
            (test_aarch64_sve2_svqshl_u32_z, "test_aarch64_sve2_svqshl_u32_z"),
            (test_aarch64_sve2_svqshl_n_u32_z, "test_aarch64_sve2_svqshl_n_u32_z"),
            (test_aarch64_sve2_svqshl_u64_m, "test_aarch64_sve2_svqshl_u64_m"),
            (test_aarch64_sve2_svqshl_n_u64_m, "test_aarch64_sve2_svqshl_n_u64_m"),
            (test_aarch64_sve2_svqshl_u64_x, "test_aarch64_sve2_svqshl_u64_x"),
            (test_aarch64_sve2_svqshl_n_u64_x, "test_aarch64_sve2_svqshl_n_u64_x"),
            (test_aarch64_sve2_svqshl_u64_z, "test_aarch64_sve2_svqshl_u64_z"),
            (test_aarch64_sve2_svqshl_n_u64_z, "test_aarch64_sve2_svqshl_n_u64_z"),
            (test_aarch64_sve2_svqshlu_n_s8_m, "test_aarch64_sve2_svqshlu_n_s8_m"),
            (
                test_aarch64_sve2_svqshlu_n_s8_m_imm_1,
                "test_aarch64_sve2_svqshlu_n_s8_m_imm_1",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s8_m_imm_7,
                "test_aarch64_sve2_svqshlu_n_s8_m_imm_7",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s8_m_imm_3,
                "test_aarch64_sve2_svqshlu_n_s8_m_imm_3",
            ),
            (test_aarch64_sve2_svqshlu_n_s8_x, "test_aarch64_sve2_svqshlu_n_s8_x"),
            (
                test_aarch64_sve2_svqshlu_n_s8_x_imm_1,
                "test_aarch64_sve2_svqshlu_n_s8_x_imm_1",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s8_x_imm_7,
                "test_aarch64_sve2_svqshlu_n_s8_x_imm_7",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s8_x_imm_3,
                "test_aarch64_sve2_svqshlu_n_s8_x_imm_3",
            ),
            (test_aarch64_sve2_svqshlu_n_s8_z, "test_aarch64_sve2_svqshlu_n_s8_z"),
            (
                test_aarch64_sve2_svqshlu_n_s8_z_imm_1,
                "test_aarch64_sve2_svqshlu_n_s8_z_imm_1",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s8_z_imm_7,
                "test_aarch64_sve2_svqshlu_n_s8_z_imm_7",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s8_z_imm_3,
                "test_aarch64_sve2_svqshlu_n_s8_z_imm_3",
            ),
            (test_aarch64_sve2_svqshlu_n_s16_m, "test_aarch64_sve2_svqshlu_n_s16_m"),
            (
                test_aarch64_sve2_svqshlu_n_s16_m_imm_1,
                "test_aarch64_sve2_svqshlu_n_s16_m_imm_1",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s16_m_imm_15,
                "test_aarch64_sve2_svqshlu_n_s16_m_imm_15",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s16_m_imm_7,
                "test_aarch64_sve2_svqshlu_n_s16_m_imm_7",
            ),
            (test_aarch64_sve2_svqshlu_n_s16_x, "test_aarch64_sve2_svqshlu_n_s16_x"),
            (
                test_aarch64_sve2_svqshlu_n_s16_x_imm_1,
                "test_aarch64_sve2_svqshlu_n_s16_x_imm_1",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s16_x_imm_15,
                "test_aarch64_sve2_svqshlu_n_s16_x_imm_15",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s16_x_imm_7,
                "test_aarch64_sve2_svqshlu_n_s16_x_imm_7",
            ),
            (test_aarch64_sve2_svqshlu_n_s16_z, "test_aarch64_sve2_svqshlu_n_s16_z"),
            (
                test_aarch64_sve2_svqshlu_n_s16_z_imm_1,
                "test_aarch64_sve2_svqshlu_n_s16_z_imm_1",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s16_z_imm_15,
                "test_aarch64_sve2_svqshlu_n_s16_z_imm_15",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s16_z_imm_7,
                "test_aarch64_sve2_svqshlu_n_s16_z_imm_7",
            ),
            (test_aarch64_sve2_svqshlu_n_s32_m, "test_aarch64_sve2_svqshlu_n_s32_m"),
            (
                test_aarch64_sve2_svqshlu_n_s32_m_imm_1,
                "test_aarch64_sve2_svqshlu_n_s32_m_imm_1",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s32_m_imm_31,
                "test_aarch64_sve2_svqshlu_n_s32_m_imm_31",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s32_m_imm_15,
                "test_aarch64_sve2_svqshlu_n_s32_m_imm_15",
            ),
            (test_aarch64_sve2_svqshlu_n_s32_x, "test_aarch64_sve2_svqshlu_n_s32_x"),
            (
                test_aarch64_sve2_svqshlu_n_s32_x_imm_1,
                "test_aarch64_sve2_svqshlu_n_s32_x_imm_1",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s32_x_imm_31,
                "test_aarch64_sve2_svqshlu_n_s32_x_imm_31",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s32_x_imm_15,
                "test_aarch64_sve2_svqshlu_n_s32_x_imm_15",
            ),
            (test_aarch64_sve2_svqshlu_n_s32_z, "test_aarch64_sve2_svqshlu_n_s32_z"),
            (
                test_aarch64_sve2_svqshlu_n_s32_z_imm_1,
                "test_aarch64_sve2_svqshlu_n_s32_z_imm_1",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s32_z_imm_31,
                "test_aarch64_sve2_svqshlu_n_s32_z_imm_31",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s32_z_imm_15,
                "test_aarch64_sve2_svqshlu_n_s32_z_imm_15",
            ),
            (test_aarch64_sve2_svqshlu_n_s64_m, "test_aarch64_sve2_svqshlu_n_s64_m"),
            (
                test_aarch64_sve2_svqshlu_n_s64_m_imm_1,
                "test_aarch64_sve2_svqshlu_n_s64_m_imm_1",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s64_m_imm_63,
                "test_aarch64_sve2_svqshlu_n_s64_m_imm_63",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s64_m_imm_31,
                "test_aarch64_sve2_svqshlu_n_s64_m_imm_31",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s64_m_imm_32,
                "test_aarch64_sve2_svqshlu_n_s64_m_imm_32",
            ),
            (test_aarch64_sve2_svqshlu_n_s64_x, "test_aarch64_sve2_svqshlu_n_s64_x"),
            (
                test_aarch64_sve2_svqshlu_n_s64_x_imm_1,
                "test_aarch64_sve2_svqshlu_n_s64_x_imm_1",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s64_x_imm_63,
                "test_aarch64_sve2_svqshlu_n_s64_x_imm_63",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s64_x_imm_31,
                "test_aarch64_sve2_svqshlu_n_s64_x_imm_31",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s64_x_imm_32,
                "test_aarch64_sve2_svqshlu_n_s64_x_imm_32",
            ),
            (test_aarch64_sve2_svqshlu_n_s64_z, "test_aarch64_sve2_svqshlu_n_s64_z"),
            (
                test_aarch64_sve2_svqshlu_n_s64_z_imm_1,
                "test_aarch64_sve2_svqshlu_n_s64_z_imm_1",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s64_z_imm_63,
                "test_aarch64_sve2_svqshlu_n_s64_z_imm_63",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s64_z_imm_31,
                "test_aarch64_sve2_svqshlu_n_s64_z_imm_31",
            ),
            (
                test_aarch64_sve2_svqshlu_n_s64_z_imm_32,
                "test_aarch64_sve2_svqshlu_n_s64_z_imm_32",
            ),
            (test_aarch64_sve2_svqshrnb_n_s16, "test_aarch64_sve2_svqshrnb_n_s16"),
            (
                test_aarch64_sve2_svqshrnb_n_s16_imm_2,
                "test_aarch64_sve2_svqshrnb_n_s16_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrnb_n_s16_imm_8,
                "test_aarch64_sve2_svqshrnb_n_s16_imm_8",
            ),
            (
                test_aarch64_sve2_svqshrnb_n_s16_imm_4,
                "test_aarch64_sve2_svqshrnb_n_s16_imm_4",
            ),
            (test_aarch64_sve2_svqshrnb_n_s32, "test_aarch64_sve2_svqshrnb_n_s32"),
            (
                test_aarch64_sve2_svqshrnb_n_s32_imm_2,
                "test_aarch64_sve2_svqshrnb_n_s32_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrnb_n_s32_imm_16,
                "test_aarch64_sve2_svqshrnb_n_s32_imm_16",
            ),
            (
                test_aarch64_sve2_svqshrnb_n_s32_imm_8,
                "test_aarch64_sve2_svqshrnb_n_s32_imm_8",
            ),
            (test_aarch64_sve2_svqshrnb_n_s64, "test_aarch64_sve2_svqshrnb_n_s64"),
            (
                test_aarch64_sve2_svqshrnb_n_s64_imm_2,
                "test_aarch64_sve2_svqshrnb_n_s64_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrnb_n_s64_imm_32,
                "test_aarch64_sve2_svqshrnb_n_s64_imm_32",
            ),
            (
                test_aarch64_sve2_svqshrnb_n_s64_imm_31,
                "test_aarch64_sve2_svqshrnb_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svqshrnb_n_s64_imm_16,
                "test_aarch64_sve2_svqshrnb_n_s64_imm_16",
            ),
            (test_aarch64_sve2_svqshrnb_n_u16, "test_aarch64_sve2_svqshrnb_n_u16"),
            (
                test_aarch64_sve2_svqshrnb_n_u16_imm_2,
                "test_aarch64_sve2_svqshrnb_n_u16_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrnb_n_u16_imm_8,
                "test_aarch64_sve2_svqshrnb_n_u16_imm_8",
            ),
            (
                test_aarch64_sve2_svqshrnb_n_u16_imm_4,
                "test_aarch64_sve2_svqshrnb_n_u16_imm_4",
            ),
            (test_aarch64_sve2_svqshrnb_n_u32, "test_aarch64_sve2_svqshrnb_n_u32"),
            (
                test_aarch64_sve2_svqshrnb_n_u32_imm_2,
                "test_aarch64_sve2_svqshrnb_n_u32_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrnb_n_u32_imm_16,
                "test_aarch64_sve2_svqshrnb_n_u32_imm_16",
            ),
            (
                test_aarch64_sve2_svqshrnb_n_u32_imm_8,
                "test_aarch64_sve2_svqshrnb_n_u32_imm_8",
            ),
            (test_aarch64_sve2_svqshrnb_n_u64, "test_aarch64_sve2_svqshrnb_n_u64"),
            (
                test_aarch64_sve2_svqshrnb_n_u64_imm_2,
                "test_aarch64_sve2_svqshrnb_n_u64_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrnb_n_u64_imm_32,
                "test_aarch64_sve2_svqshrnb_n_u64_imm_32",
            ),
            (
                test_aarch64_sve2_svqshrnb_n_u64_imm_31,
                "test_aarch64_sve2_svqshrnb_n_u64_imm_31",
            ),
            (
                test_aarch64_sve2_svqshrnb_n_u64_imm_16,
                "test_aarch64_sve2_svqshrnb_n_u64_imm_16",
            ),
            (test_aarch64_sve2_svqshrnt_n_s16, "test_aarch64_sve2_svqshrnt_n_s16"),
            (
                test_aarch64_sve2_svqshrnt_n_s16_imm_2,
                "test_aarch64_sve2_svqshrnt_n_s16_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrnt_n_s16_imm_8,
                "test_aarch64_sve2_svqshrnt_n_s16_imm_8",
            ),
            (
                test_aarch64_sve2_svqshrnt_n_s16_imm_4,
                "test_aarch64_sve2_svqshrnt_n_s16_imm_4",
            ),
            (test_aarch64_sve2_svqshrnt_n_s32, "test_aarch64_sve2_svqshrnt_n_s32"),
            (
                test_aarch64_sve2_svqshrnt_n_s32_imm_2,
                "test_aarch64_sve2_svqshrnt_n_s32_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrnt_n_s32_imm_16,
                "test_aarch64_sve2_svqshrnt_n_s32_imm_16",
            ),
            (
                test_aarch64_sve2_svqshrnt_n_s32_imm_8,
                "test_aarch64_sve2_svqshrnt_n_s32_imm_8",
            ),
            (test_aarch64_sve2_svqshrnt_n_s64, "test_aarch64_sve2_svqshrnt_n_s64"),
            (
                test_aarch64_sve2_svqshrnt_n_s64_imm_2,
                "test_aarch64_sve2_svqshrnt_n_s64_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrnt_n_s64_imm_32,
                "test_aarch64_sve2_svqshrnt_n_s64_imm_32",
            ),
            (
                test_aarch64_sve2_svqshrnt_n_s64_imm_31,
                "test_aarch64_sve2_svqshrnt_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svqshrnt_n_s64_imm_16,
                "test_aarch64_sve2_svqshrnt_n_s64_imm_16",
            ),
            (test_aarch64_sve2_svqshrnt_n_u16, "test_aarch64_sve2_svqshrnt_n_u16"),
            (
                test_aarch64_sve2_svqshrnt_n_u16_imm_2,
                "test_aarch64_sve2_svqshrnt_n_u16_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrnt_n_u16_imm_8,
                "test_aarch64_sve2_svqshrnt_n_u16_imm_8",
            ),
            (
                test_aarch64_sve2_svqshrnt_n_u16_imm_4,
                "test_aarch64_sve2_svqshrnt_n_u16_imm_4",
            ),
            (test_aarch64_sve2_svqshrnt_n_u32, "test_aarch64_sve2_svqshrnt_n_u32"),
            (
                test_aarch64_sve2_svqshrnt_n_u32_imm_2,
                "test_aarch64_sve2_svqshrnt_n_u32_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrnt_n_u32_imm_16,
                "test_aarch64_sve2_svqshrnt_n_u32_imm_16",
            ),
            (
                test_aarch64_sve2_svqshrnt_n_u32_imm_8,
                "test_aarch64_sve2_svqshrnt_n_u32_imm_8",
            ),
            (test_aarch64_sve2_svqshrnt_n_u64, "test_aarch64_sve2_svqshrnt_n_u64"),
            (
                test_aarch64_sve2_svqshrnt_n_u64_imm_2,
                "test_aarch64_sve2_svqshrnt_n_u64_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrnt_n_u64_imm_32,
                "test_aarch64_sve2_svqshrnt_n_u64_imm_32",
            ),
            (
                test_aarch64_sve2_svqshrnt_n_u64_imm_31,
                "test_aarch64_sve2_svqshrnt_n_u64_imm_31",
            ),
            (
                test_aarch64_sve2_svqshrnt_n_u64_imm_16,
                "test_aarch64_sve2_svqshrnt_n_u64_imm_16",
            ),
            (test_aarch64_sve2_svqshrunb_n_s16, "test_aarch64_sve2_svqshrunb_n_s16"),
            (
                test_aarch64_sve2_svqshrunb_n_s16_imm_2,
                "test_aarch64_sve2_svqshrunb_n_s16_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrunb_n_s16_imm_8,
                "test_aarch64_sve2_svqshrunb_n_s16_imm_8",
            ),
            (
                test_aarch64_sve2_svqshrunb_n_s16_imm_4,
                "test_aarch64_sve2_svqshrunb_n_s16_imm_4",
            ),
            (test_aarch64_sve2_svqshrunb_n_s32, "test_aarch64_sve2_svqshrunb_n_s32"),
            (
                test_aarch64_sve2_svqshrunb_n_s32_imm_2,
                "test_aarch64_sve2_svqshrunb_n_s32_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrunb_n_s32_imm_16,
                "test_aarch64_sve2_svqshrunb_n_s32_imm_16",
            ),
            (
                test_aarch64_sve2_svqshrunb_n_s32_imm_8,
                "test_aarch64_sve2_svqshrunb_n_s32_imm_8",
            ),
            (test_aarch64_sve2_svqshrunb_n_s64, "test_aarch64_sve2_svqshrunb_n_s64"),
            (
                test_aarch64_sve2_svqshrunb_n_s64_imm_2,
                "test_aarch64_sve2_svqshrunb_n_s64_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrunb_n_s64_imm_32,
                "test_aarch64_sve2_svqshrunb_n_s64_imm_32",
            ),
            (
                test_aarch64_sve2_svqshrunb_n_s64_imm_31,
                "test_aarch64_sve2_svqshrunb_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svqshrunb_n_s64_imm_16,
                "test_aarch64_sve2_svqshrunb_n_s64_imm_16",
            ),
            (test_aarch64_sve2_svqshrunt_n_s16, "test_aarch64_sve2_svqshrunt_n_s16"),
            (
                test_aarch64_sve2_svqshrunt_n_s16_imm_2,
                "test_aarch64_sve2_svqshrunt_n_s16_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrunt_n_s16_imm_8,
                "test_aarch64_sve2_svqshrunt_n_s16_imm_8",
            ),
            (
                test_aarch64_sve2_svqshrunt_n_s16_imm_4,
                "test_aarch64_sve2_svqshrunt_n_s16_imm_4",
            ),
            (test_aarch64_sve2_svqshrunt_n_s32, "test_aarch64_sve2_svqshrunt_n_s32"),
            (
                test_aarch64_sve2_svqshrunt_n_s32_imm_2,
                "test_aarch64_sve2_svqshrunt_n_s32_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrunt_n_s32_imm_16,
                "test_aarch64_sve2_svqshrunt_n_s32_imm_16",
            ),
            (
                test_aarch64_sve2_svqshrunt_n_s32_imm_8,
                "test_aarch64_sve2_svqshrunt_n_s32_imm_8",
            ),
            (test_aarch64_sve2_svqshrunt_n_s64, "test_aarch64_sve2_svqshrunt_n_s64"),
            (
                test_aarch64_sve2_svqshrunt_n_s64_imm_2,
                "test_aarch64_sve2_svqshrunt_n_s64_imm_2",
            ),
            (
                test_aarch64_sve2_svqshrunt_n_s64_imm_32,
                "test_aarch64_sve2_svqshrunt_n_s64_imm_32",
            ),
            (
                test_aarch64_sve2_svqshrunt_n_s64_imm_31,
                "test_aarch64_sve2_svqshrunt_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svqshrunt_n_s64_imm_16,
                "test_aarch64_sve2_svqshrunt_n_s64_imm_16",
            ),
            (test_aarch64_sve2_svqsub_s8_m, "test_aarch64_sve2_svqsub_s8_m"),
            (test_aarch64_sve2_svqsub_n_s8_m, "test_aarch64_sve2_svqsub_n_s8_m"),
            (test_aarch64_sve2_svqsub_s8_x, "test_aarch64_sve2_svqsub_s8_x"),
            (test_aarch64_sve2_svqsub_n_s8_x, "test_aarch64_sve2_svqsub_n_s8_x"),
            (test_aarch64_sve2_svqsub_s8_z, "test_aarch64_sve2_svqsub_s8_z"),
            (test_aarch64_sve2_svqsub_n_s8_z, "test_aarch64_sve2_svqsub_n_s8_z"),
            (test_aarch64_sve2_svqsub_s16_m, "test_aarch64_sve2_svqsub_s16_m"),
            (test_aarch64_sve2_svqsub_n_s16_m, "test_aarch64_sve2_svqsub_n_s16_m"),
            (test_aarch64_sve2_svqsub_s16_x, "test_aarch64_sve2_svqsub_s16_x"),
            (test_aarch64_sve2_svqsub_n_s16_x, "test_aarch64_sve2_svqsub_n_s16_x"),
            (test_aarch64_sve2_svqsub_s16_z, "test_aarch64_sve2_svqsub_s16_z"),
            (test_aarch64_sve2_svqsub_n_s16_z, "test_aarch64_sve2_svqsub_n_s16_z"),
            (test_aarch64_sve2_svqsub_s32_m, "test_aarch64_sve2_svqsub_s32_m"),
            (test_aarch64_sve2_svqsub_n_s32_m, "test_aarch64_sve2_svqsub_n_s32_m"),
            (test_aarch64_sve2_svqsub_s32_x, "test_aarch64_sve2_svqsub_s32_x"),
            (test_aarch64_sve2_svqsub_n_s32_x, "test_aarch64_sve2_svqsub_n_s32_x"),
            (test_aarch64_sve2_svqsub_s32_z, "test_aarch64_sve2_svqsub_s32_z"),
            (test_aarch64_sve2_svqsub_n_s32_z, "test_aarch64_sve2_svqsub_n_s32_z"),
            (test_aarch64_sve2_svqsub_s64_m, "test_aarch64_sve2_svqsub_s64_m"),
            (test_aarch64_sve2_svqsub_n_s64_m, "test_aarch64_sve2_svqsub_n_s64_m"),
            (test_aarch64_sve2_svqsub_s64_x, "test_aarch64_sve2_svqsub_s64_x"),
            (test_aarch64_sve2_svqsub_n_s64_x, "test_aarch64_sve2_svqsub_n_s64_x"),
            (test_aarch64_sve2_svqsub_s64_z, "test_aarch64_sve2_svqsub_s64_z"),
            (test_aarch64_sve2_svqsub_n_s64_z, "test_aarch64_sve2_svqsub_n_s64_z"),
            (test_aarch64_sve2_svqsub_u8_m, "test_aarch64_sve2_svqsub_u8_m"),
            (test_aarch64_sve2_svqsub_n_u8_m, "test_aarch64_sve2_svqsub_n_u8_m"),
            (test_aarch64_sve2_svqsub_u8_x, "test_aarch64_sve2_svqsub_u8_x"),
            (test_aarch64_sve2_svqsub_n_u8_x, "test_aarch64_sve2_svqsub_n_u8_x"),
            (test_aarch64_sve2_svqsub_u8_z, "test_aarch64_sve2_svqsub_u8_z"),
            (test_aarch64_sve2_svqsub_n_u8_z, "test_aarch64_sve2_svqsub_n_u8_z"),
            (test_aarch64_sve2_svqsub_u16_m, "test_aarch64_sve2_svqsub_u16_m"),
            (test_aarch64_sve2_svqsub_n_u16_m, "test_aarch64_sve2_svqsub_n_u16_m"),
            (test_aarch64_sve2_svqsub_u16_x, "test_aarch64_sve2_svqsub_u16_x"),
            (test_aarch64_sve2_svqsub_n_u16_x, "test_aarch64_sve2_svqsub_n_u16_x"),
            (test_aarch64_sve2_svqsub_u16_z, "test_aarch64_sve2_svqsub_u16_z"),
            (test_aarch64_sve2_svqsub_n_u16_z, "test_aarch64_sve2_svqsub_n_u16_z"),
            (test_aarch64_sve2_svqsub_u32_m, "test_aarch64_sve2_svqsub_u32_m"),
            (test_aarch64_sve2_svqsub_n_u32_m, "test_aarch64_sve2_svqsub_n_u32_m"),
            (test_aarch64_sve2_svqsub_u32_x, "test_aarch64_sve2_svqsub_u32_x"),
            (test_aarch64_sve2_svqsub_n_u32_x, "test_aarch64_sve2_svqsub_n_u32_x"),
            (test_aarch64_sve2_svqsub_u32_z, "test_aarch64_sve2_svqsub_u32_z"),
            (test_aarch64_sve2_svqsub_n_u32_z, "test_aarch64_sve2_svqsub_n_u32_z"),
            (test_aarch64_sve2_svqsub_u64_m, "test_aarch64_sve2_svqsub_u64_m"),
            (test_aarch64_sve2_svqsub_n_u64_m, "test_aarch64_sve2_svqsub_n_u64_m"),
            (test_aarch64_sve2_svqsub_u64_x, "test_aarch64_sve2_svqsub_u64_x"),
            (test_aarch64_sve2_svqsub_n_u64_x, "test_aarch64_sve2_svqsub_n_u64_x"),
            (test_aarch64_sve2_svqsub_u64_z, "test_aarch64_sve2_svqsub_u64_z"),
            (test_aarch64_sve2_svqsub_n_u64_z, "test_aarch64_sve2_svqsub_n_u64_z"),
            (test_aarch64_sve2_svqsubr_s8_m, "test_aarch64_sve2_svqsubr_s8_m"),
            (test_aarch64_sve2_svqsubr_n_s8_m, "test_aarch64_sve2_svqsubr_n_s8_m"),
            (test_aarch64_sve2_svqsubr_s8_x, "test_aarch64_sve2_svqsubr_s8_x"),
            (test_aarch64_sve2_svqsubr_n_s8_x, "test_aarch64_sve2_svqsubr_n_s8_x"),
            (test_aarch64_sve2_svqsubr_s8_z, "test_aarch64_sve2_svqsubr_s8_z"),
            (test_aarch64_sve2_svqsubr_n_s8_z, "test_aarch64_sve2_svqsubr_n_s8_z"),
            (test_aarch64_sve2_svqsubr_s16_m, "test_aarch64_sve2_svqsubr_s16_m"),
            (test_aarch64_sve2_svqsubr_n_s16_m, "test_aarch64_sve2_svqsubr_n_s16_m"),
            (test_aarch64_sve2_svqsubr_s16_x, "test_aarch64_sve2_svqsubr_s16_x"),
            (test_aarch64_sve2_svqsubr_n_s16_x, "test_aarch64_sve2_svqsubr_n_s16_x"),
            (test_aarch64_sve2_svqsubr_s16_z, "test_aarch64_sve2_svqsubr_s16_z"),
            (test_aarch64_sve2_svqsubr_n_s16_z, "test_aarch64_sve2_svqsubr_n_s16_z"),
            (test_aarch64_sve2_svqsubr_s32_m, "test_aarch64_sve2_svqsubr_s32_m"),
            (test_aarch64_sve2_svqsubr_n_s32_m, "test_aarch64_sve2_svqsubr_n_s32_m"),
            (test_aarch64_sve2_svqsubr_s32_x, "test_aarch64_sve2_svqsubr_s32_x"),
            (test_aarch64_sve2_svqsubr_n_s32_x, "test_aarch64_sve2_svqsubr_n_s32_x"),
            (test_aarch64_sve2_svqsubr_s32_z, "test_aarch64_sve2_svqsubr_s32_z"),
            (test_aarch64_sve2_svqsubr_n_s32_z, "test_aarch64_sve2_svqsubr_n_s32_z"),
            (test_aarch64_sve2_svqsubr_s64_m, "test_aarch64_sve2_svqsubr_s64_m"),
            (test_aarch64_sve2_svqsubr_n_s64_m, "test_aarch64_sve2_svqsubr_n_s64_m"),
            (test_aarch64_sve2_svqsubr_s64_x, "test_aarch64_sve2_svqsubr_s64_x"),
            (test_aarch64_sve2_svqsubr_n_s64_x, "test_aarch64_sve2_svqsubr_n_s64_x"),
            (test_aarch64_sve2_svqsubr_s64_z, "test_aarch64_sve2_svqsubr_s64_z"),
            (test_aarch64_sve2_svqsubr_n_s64_z, "test_aarch64_sve2_svqsubr_n_s64_z"),
            (test_aarch64_sve2_svqsubr_u8_m, "test_aarch64_sve2_svqsubr_u8_m"),
            (test_aarch64_sve2_svqsubr_n_u8_m, "test_aarch64_sve2_svqsubr_n_u8_m"),
            (test_aarch64_sve2_svqsubr_u8_x, "test_aarch64_sve2_svqsubr_u8_x"),
            (test_aarch64_sve2_svqsubr_n_u8_x, "test_aarch64_sve2_svqsubr_n_u8_x"),
            (test_aarch64_sve2_svqsubr_u8_z, "test_aarch64_sve2_svqsubr_u8_z"),
            (test_aarch64_sve2_svqsubr_n_u8_z, "test_aarch64_sve2_svqsubr_n_u8_z"),
            (test_aarch64_sve2_svqsubr_u16_m, "test_aarch64_sve2_svqsubr_u16_m"),
            (test_aarch64_sve2_svqsubr_n_u16_m, "test_aarch64_sve2_svqsubr_n_u16_m"),
            (test_aarch64_sve2_svqsubr_u16_x, "test_aarch64_sve2_svqsubr_u16_x"),
            (test_aarch64_sve2_svqsubr_n_u16_x, "test_aarch64_sve2_svqsubr_n_u16_x"),
            (test_aarch64_sve2_svqsubr_u16_z, "test_aarch64_sve2_svqsubr_u16_z"),
            (test_aarch64_sve2_svqsubr_n_u16_z, "test_aarch64_sve2_svqsubr_n_u16_z"),
            (test_aarch64_sve2_svqsubr_u32_m, "test_aarch64_sve2_svqsubr_u32_m"),
            (test_aarch64_sve2_svqsubr_n_u32_m, "test_aarch64_sve2_svqsubr_n_u32_m"),
            (test_aarch64_sve2_svqsubr_u32_x, "test_aarch64_sve2_svqsubr_u32_x"),
            (test_aarch64_sve2_svqsubr_n_u32_x, "test_aarch64_sve2_svqsubr_n_u32_x"),
            (test_aarch64_sve2_svqsubr_u32_z, "test_aarch64_sve2_svqsubr_u32_z"),
            (test_aarch64_sve2_svqsubr_n_u32_z, "test_aarch64_sve2_svqsubr_n_u32_z"),
            (test_aarch64_sve2_svqsubr_u64_m, "test_aarch64_sve2_svqsubr_u64_m"),
            (test_aarch64_sve2_svqsubr_n_u64_m, "test_aarch64_sve2_svqsubr_n_u64_m"),
            (test_aarch64_sve2_svqsubr_u64_x, "test_aarch64_sve2_svqsubr_u64_x"),
            (test_aarch64_sve2_svqsubr_n_u64_x, "test_aarch64_sve2_svqsubr_n_u64_x"),
            (test_aarch64_sve2_svqsubr_u64_z, "test_aarch64_sve2_svqsubr_u64_z"),
            (test_aarch64_sve2_svqsubr_n_u64_z, "test_aarch64_sve2_svqsubr_n_u64_z"),
            (test_aarch64_sve2_svqxtnb_s16, "test_aarch64_sve2_svqxtnb_s16"),
            (test_aarch64_sve2_svqxtnb_s32, "test_aarch64_sve2_svqxtnb_s32"),
            (test_aarch64_sve2_svqxtnb_s64, "test_aarch64_sve2_svqxtnb_s64"),
            (test_aarch64_sve2_svqxtnb_u16, "test_aarch64_sve2_svqxtnb_u16"),
            (test_aarch64_sve2_svqxtnb_u32, "test_aarch64_sve2_svqxtnb_u32"),
            (test_aarch64_sve2_svqxtnb_u64, "test_aarch64_sve2_svqxtnb_u64"),
            (test_aarch64_sve2_svqxtnt_s16, "test_aarch64_sve2_svqxtnt_s16"),
            (test_aarch64_sve2_svqxtnt_s32, "test_aarch64_sve2_svqxtnt_s32"),
            (test_aarch64_sve2_svqxtnt_s64, "test_aarch64_sve2_svqxtnt_s64"),
            (test_aarch64_sve2_svqxtnt_u16, "test_aarch64_sve2_svqxtnt_u16"),
            (test_aarch64_sve2_svqxtnt_u32, "test_aarch64_sve2_svqxtnt_u32"),
            (test_aarch64_sve2_svqxtnt_u64, "test_aarch64_sve2_svqxtnt_u64"),
            (test_aarch64_sve2_svqxtunb_s16, "test_aarch64_sve2_svqxtunb_s16"),
            (test_aarch64_sve2_svqxtunb_s32, "test_aarch64_sve2_svqxtunb_s32"),
            (test_aarch64_sve2_svqxtunb_s64, "test_aarch64_sve2_svqxtunb_s64"),
            (test_aarch64_sve2_svqxtunt_s16, "test_aarch64_sve2_svqxtunt_s16"),
            (test_aarch64_sve2_svqxtunt_s32, "test_aarch64_sve2_svqxtunt_s32"),
            (test_aarch64_sve2_svqxtunt_s64, "test_aarch64_sve2_svqxtunt_s64"),
            (test_aarch64_sve2_svraddhnb_s16, "test_aarch64_sve2_svraddhnb_s16"),
            (test_aarch64_sve2_svraddhnb_n_s16, "test_aarch64_sve2_svraddhnb_n_s16"),
            (test_aarch64_sve2_svraddhnb_s32, "test_aarch64_sve2_svraddhnb_s32"),
            (test_aarch64_sve2_svraddhnb_n_s32, "test_aarch64_sve2_svraddhnb_n_s32"),
            (test_aarch64_sve2_svraddhnb_s64, "test_aarch64_sve2_svraddhnb_s64"),
            (test_aarch64_sve2_svraddhnb_n_s64, "test_aarch64_sve2_svraddhnb_n_s64"),
            (test_aarch64_sve2_svraddhnb_u16, "test_aarch64_sve2_svraddhnb_u16"),
            (test_aarch64_sve2_svraddhnb_n_u16, "test_aarch64_sve2_svraddhnb_n_u16"),
            (test_aarch64_sve2_svraddhnb_u32, "test_aarch64_sve2_svraddhnb_u32"),
            (test_aarch64_sve2_svraddhnb_n_u32, "test_aarch64_sve2_svraddhnb_n_u32"),
            (test_aarch64_sve2_svraddhnb_u64, "test_aarch64_sve2_svraddhnb_u64"),
            (test_aarch64_sve2_svraddhnb_n_u64, "test_aarch64_sve2_svraddhnb_n_u64"),
            (test_aarch64_sve2_svraddhnt_s16, "test_aarch64_sve2_svraddhnt_s16"),
            (test_aarch64_sve2_svraddhnt_n_s16, "test_aarch64_sve2_svraddhnt_n_s16"),
            (test_aarch64_sve2_svraddhnt_s32, "test_aarch64_sve2_svraddhnt_s32"),
            (test_aarch64_sve2_svraddhnt_n_s32, "test_aarch64_sve2_svraddhnt_n_s32"),
            (test_aarch64_sve2_svraddhnt_s64, "test_aarch64_sve2_svraddhnt_s64"),
            (test_aarch64_sve2_svraddhnt_n_s64, "test_aarch64_sve2_svraddhnt_n_s64"),
            (test_aarch64_sve2_svraddhnt_u16, "test_aarch64_sve2_svraddhnt_u16"),
            (test_aarch64_sve2_svraddhnt_n_u16, "test_aarch64_sve2_svraddhnt_n_u16"),
            (test_aarch64_sve2_svraddhnt_u32, "test_aarch64_sve2_svraddhnt_u32"),
            (test_aarch64_sve2_svraddhnt_n_u32, "test_aarch64_sve2_svraddhnt_n_u32"),
            (test_aarch64_sve2_svraddhnt_u64, "test_aarch64_sve2_svraddhnt_u64"),
            (test_aarch64_sve2_svraddhnt_n_u64, "test_aarch64_sve2_svraddhnt_n_u64"),
            (test_aarch64_sve2_svrax1_s64, "test_aarch64_sve2_svrax1_s64"),
            (test_aarch64_sve2_svrax1_u64, "test_aarch64_sve2_svrax1_u64"),
            (test_aarch64_sve2_svrecpe_u32_m, "test_aarch64_sve2_svrecpe_u32_m"),
            (test_aarch64_sve2_svrecpe_u32_x, "test_aarch64_sve2_svrecpe_u32_x"),
            (test_aarch64_sve2_svrecpe_u32_z, "test_aarch64_sve2_svrecpe_u32_z"),
            (test_aarch64_sve2_svrhadd_s8_m, "test_aarch64_sve2_svrhadd_s8_m"),
            (test_aarch64_sve2_svrhadd_n_s8_m, "test_aarch64_sve2_svrhadd_n_s8_m"),
            (test_aarch64_sve2_svrhadd_s8_x, "test_aarch64_sve2_svrhadd_s8_x"),
            (test_aarch64_sve2_svrhadd_n_s8_x, "test_aarch64_sve2_svrhadd_n_s8_x"),
            (test_aarch64_sve2_svrhadd_s8_z, "test_aarch64_sve2_svrhadd_s8_z"),
            (test_aarch64_sve2_svrhadd_n_s8_z, "test_aarch64_sve2_svrhadd_n_s8_z"),
            (test_aarch64_sve2_svrhadd_s16_m, "test_aarch64_sve2_svrhadd_s16_m"),
            (test_aarch64_sve2_svrhadd_n_s16_m, "test_aarch64_sve2_svrhadd_n_s16_m"),
            (test_aarch64_sve2_svrhadd_s16_x, "test_aarch64_sve2_svrhadd_s16_x"),
            (test_aarch64_sve2_svrhadd_n_s16_x, "test_aarch64_sve2_svrhadd_n_s16_x"),
            (test_aarch64_sve2_svrhadd_s16_z, "test_aarch64_sve2_svrhadd_s16_z"),
            (test_aarch64_sve2_svrhadd_n_s16_z, "test_aarch64_sve2_svrhadd_n_s16_z"),
            (test_aarch64_sve2_svrhadd_s32_m, "test_aarch64_sve2_svrhadd_s32_m"),
            (test_aarch64_sve2_svrhadd_n_s32_m, "test_aarch64_sve2_svrhadd_n_s32_m"),
            (test_aarch64_sve2_svrhadd_s32_x, "test_aarch64_sve2_svrhadd_s32_x"),
            (test_aarch64_sve2_svrhadd_n_s32_x, "test_aarch64_sve2_svrhadd_n_s32_x"),
            (test_aarch64_sve2_svrhadd_s32_z, "test_aarch64_sve2_svrhadd_s32_z"),
            (test_aarch64_sve2_svrhadd_n_s32_z, "test_aarch64_sve2_svrhadd_n_s32_z"),
            (test_aarch64_sve2_svrhadd_s64_m, "test_aarch64_sve2_svrhadd_s64_m"),
            (test_aarch64_sve2_svrhadd_n_s64_m, "test_aarch64_sve2_svrhadd_n_s64_m"),
            (test_aarch64_sve2_svrhadd_s64_x, "test_aarch64_sve2_svrhadd_s64_x"),
            (test_aarch64_sve2_svrhadd_n_s64_x, "test_aarch64_sve2_svrhadd_n_s64_x"),
            (test_aarch64_sve2_svrhadd_s64_z, "test_aarch64_sve2_svrhadd_s64_z"),
            (test_aarch64_sve2_svrhadd_n_s64_z, "test_aarch64_sve2_svrhadd_n_s64_z"),
            (test_aarch64_sve2_svrhadd_u8_m, "test_aarch64_sve2_svrhadd_u8_m"),
            (test_aarch64_sve2_svrhadd_n_u8_m, "test_aarch64_sve2_svrhadd_n_u8_m"),
            (test_aarch64_sve2_svrhadd_u8_x, "test_aarch64_sve2_svrhadd_u8_x"),
            (test_aarch64_sve2_svrhadd_n_u8_x, "test_aarch64_sve2_svrhadd_n_u8_x"),
            (test_aarch64_sve2_svrhadd_u8_z, "test_aarch64_sve2_svrhadd_u8_z"),
            (test_aarch64_sve2_svrhadd_n_u8_z, "test_aarch64_sve2_svrhadd_n_u8_z"),
            (test_aarch64_sve2_svrhadd_u16_m, "test_aarch64_sve2_svrhadd_u16_m"),
            (test_aarch64_sve2_svrhadd_n_u16_m, "test_aarch64_sve2_svrhadd_n_u16_m"),
            (test_aarch64_sve2_svrhadd_u16_x, "test_aarch64_sve2_svrhadd_u16_x"),
            (test_aarch64_sve2_svrhadd_n_u16_x, "test_aarch64_sve2_svrhadd_n_u16_x"),
            (test_aarch64_sve2_svrhadd_u16_z, "test_aarch64_sve2_svrhadd_u16_z"),
            (test_aarch64_sve2_svrhadd_n_u16_z, "test_aarch64_sve2_svrhadd_n_u16_z"),
            (test_aarch64_sve2_svrhadd_u32_m, "test_aarch64_sve2_svrhadd_u32_m"),
            (test_aarch64_sve2_svrhadd_n_u32_m, "test_aarch64_sve2_svrhadd_n_u32_m"),
            (test_aarch64_sve2_svrhadd_u32_x, "test_aarch64_sve2_svrhadd_u32_x"),
            (test_aarch64_sve2_svrhadd_n_u32_x, "test_aarch64_sve2_svrhadd_n_u32_x"),
            (test_aarch64_sve2_svrhadd_u32_z, "test_aarch64_sve2_svrhadd_u32_z"),
            (test_aarch64_sve2_svrhadd_n_u32_z, "test_aarch64_sve2_svrhadd_n_u32_z"),
            (test_aarch64_sve2_svrhadd_u64_m, "test_aarch64_sve2_svrhadd_u64_m"),
            (test_aarch64_sve2_svrhadd_n_u64_m, "test_aarch64_sve2_svrhadd_n_u64_m"),
            (test_aarch64_sve2_svrhadd_u64_x, "test_aarch64_sve2_svrhadd_u64_x"),
            (test_aarch64_sve2_svrhadd_n_u64_x, "test_aarch64_sve2_svrhadd_n_u64_x"),
            (test_aarch64_sve2_svrhadd_u64_z, "test_aarch64_sve2_svrhadd_u64_z"),
            (test_aarch64_sve2_svrhadd_n_u64_z, "test_aarch64_sve2_svrhadd_n_u64_z"),
            (test_aarch64_sve2_svrshl_s8_m, "test_aarch64_sve2_svrshl_s8_m"),
            (test_aarch64_sve2_svrshl_n_s8_m, "test_aarch64_sve2_svrshl_n_s8_m"),
            (test_aarch64_sve2_svrshl_s8_x, "test_aarch64_sve2_svrshl_s8_x"),
            (test_aarch64_sve2_svrshl_n_s8_x, "test_aarch64_sve2_svrshl_n_s8_x"),
            (test_aarch64_sve2_svrshl_s8_z, "test_aarch64_sve2_svrshl_s8_z"),
            (test_aarch64_sve2_svrshl_n_s8_z, "test_aarch64_sve2_svrshl_n_s8_z"),
            (test_aarch64_sve2_svrshl_s16_m, "test_aarch64_sve2_svrshl_s16_m"),
            (test_aarch64_sve2_svrshl_n_s16_m, "test_aarch64_sve2_svrshl_n_s16_m"),
            (test_aarch64_sve2_svrshl_s16_x, "test_aarch64_sve2_svrshl_s16_x"),
            (test_aarch64_sve2_svrshl_n_s16_x, "test_aarch64_sve2_svrshl_n_s16_x"),
            (test_aarch64_sve2_svrshl_s16_z, "test_aarch64_sve2_svrshl_s16_z"),
            (test_aarch64_sve2_svrshl_n_s16_z, "test_aarch64_sve2_svrshl_n_s16_z"),
            (test_aarch64_sve2_svrshl_s32_m, "test_aarch64_sve2_svrshl_s32_m"),
            (test_aarch64_sve2_svrshl_n_s32_m, "test_aarch64_sve2_svrshl_n_s32_m"),
            (test_aarch64_sve2_svrshl_s32_x, "test_aarch64_sve2_svrshl_s32_x"),
            (test_aarch64_sve2_svrshl_n_s32_x, "test_aarch64_sve2_svrshl_n_s32_x"),
            (test_aarch64_sve2_svrshl_s32_z, "test_aarch64_sve2_svrshl_s32_z"),
            (test_aarch64_sve2_svrshl_n_s32_z, "test_aarch64_sve2_svrshl_n_s32_z"),
            (test_aarch64_sve2_svrshl_s64_m, "test_aarch64_sve2_svrshl_s64_m"),
            (test_aarch64_sve2_svrshl_n_s64_m, "test_aarch64_sve2_svrshl_n_s64_m"),
            (test_aarch64_sve2_svrshl_s64_x, "test_aarch64_sve2_svrshl_s64_x"),
            (test_aarch64_sve2_svrshl_n_s64_x, "test_aarch64_sve2_svrshl_n_s64_x"),
            (test_aarch64_sve2_svrshl_s64_z, "test_aarch64_sve2_svrshl_s64_z"),
            (test_aarch64_sve2_svrshl_n_s64_z, "test_aarch64_sve2_svrshl_n_s64_z"),
            (test_aarch64_sve2_svrshl_u8_m, "test_aarch64_sve2_svrshl_u8_m"),
            (test_aarch64_sve2_svrshl_n_u8_m, "test_aarch64_sve2_svrshl_n_u8_m"),
            (test_aarch64_sve2_svrshl_u8_x, "test_aarch64_sve2_svrshl_u8_x"),
            (test_aarch64_sve2_svrshl_n_u8_x, "test_aarch64_sve2_svrshl_n_u8_x"),
            (test_aarch64_sve2_svrshl_u8_z, "test_aarch64_sve2_svrshl_u8_z"),
            (test_aarch64_sve2_svrshl_n_u8_z, "test_aarch64_sve2_svrshl_n_u8_z"),
            (test_aarch64_sve2_svrshl_u16_m, "test_aarch64_sve2_svrshl_u16_m"),
            (test_aarch64_sve2_svrshl_n_u16_m, "test_aarch64_sve2_svrshl_n_u16_m"),
            (test_aarch64_sve2_svrshl_u16_x, "test_aarch64_sve2_svrshl_u16_x"),
            (test_aarch64_sve2_svrshl_n_u16_x, "test_aarch64_sve2_svrshl_n_u16_x"),
            (test_aarch64_sve2_svrshl_u16_z, "test_aarch64_sve2_svrshl_u16_z"),
            (test_aarch64_sve2_svrshl_n_u16_z, "test_aarch64_sve2_svrshl_n_u16_z"),
            (test_aarch64_sve2_svrshl_u32_m, "test_aarch64_sve2_svrshl_u32_m"),
            (test_aarch64_sve2_svrshl_n_u32_m, "test_aarch64_sve2_svrshl_n_u32_m"),
            (test_aarch64_sve2_svrshl_u32_x, "test_aarch64_sve2_svrshl_u32_x"),
            (test_aarch64_sve2_svrshl_n_u32_x, "test_aarch64_sve2_svrshl_n_u32_x"),
            (test_aarch64_sve2_svrshl_u32_z, "test_aarch64_sve2_svrshl_u32_z"),
            (test_aarch64_sve2_svrshl_n_u32_z, "test_aarch64_sve2_svrshl_n_u32_z"),
            (test_aarch64_sve2_svrshl_u64_m, "test_aarch64_sve2_svrshl_u64_m"),
            (test_aarch64_sve2_svrshl_n_u64_m, "test_aarch64_sve2_svrshl_n_u64_m"),
            (test_aarch64_sve2_svrshl_u64_x, "test_aarch64_sve2_svrshl_u64_x"),
            (test_aarch64_sve2_svrshl_n_u64_x, "test_aarch64_sve2_svrshl_n_u64_x"),
            (test_aarch64_sve2_svrshl_u64_z, "test_aarch64_sve2_svrshl_u64_z"),
            (test_aarch64_sve2_svrshl_n_u64_z, "test_aarch64_sve2_svrshl_n_u64_z"),
            (test_aarch64_sve2_svrshr_n_s8_m, "test_aarch64_sve2_svrshr_n_s8_m"),
            (
                test_aarch64_sve2_svrshr_n_s8_m_imm_2,
                "test_aarch64_sve2_svrshr_n_s8_m_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_s8_m_imm_8,
                "test_aarch64_sve2_svrshr_n_s8_m_imm_8",
            ),
            (
                test_aarch64_sve2_svrshr_n_s8_m_imm_4,
                "test_aarch64_sve2_svrshr_n_s8_m_imm_4",
            ),
            (test_aarch64_sve2_svrshr_n_s8_x, "test_aarch64_sve2_svrshr_n_s8_x"),
            (
                test_aarch64_sve2_svrshr_n_s8_x_imm_2,
                "test_aarch64_sve2_svrshr_n_s8_x_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_s8_x_imm_8,
                "test_aarch64_sve2_svrshr_n_s8_x_imm_8",
            ),
            (
                test_aarch64_sve2_svrshr_n_s8_x_imm_4,
                "test_aarch64_sve2_svrshr_n_s8_x_imm_4",
            ),
            (test_aarch64_sve2_svrshr_n_s8_z, "test_aarch64_sve2_svrshr_n_s8_z"),
            (
                test_aarch64_sve2_svrshr_n_s8_z_imm_2,
                "test_aarch64_sve2_svrshr_n_s8_z_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_s8_z_imm_8,
                "test_aarch64_sve2_svrshr_n_s8_z_imm_8",
            ),
            (
                test_aarch64_sve2_svrshr_n_s8_z_imm_4,
                "test_aarch64_sve2_svrshr_n_s8_z_imm_4",
            ),
            (test_aarch64_sve2_svrshr_n_s16_m, "test_aarch64_sve2_svrshr_n_s16_m"),
            (
                test_aarch64_sve2_svrshr_n_s16_m_imm_2,
                "test_aarch64_sve2_svrshr_n_s16_m_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_s16_m_imm_16,
                "test_aarch64_sve2_svrshr_n_s16_m_imm_16",
            ),
            (
                test_aarch64_sve2_svrshr_n_s16_m_imm_8,
                "test_aarch64_sve2_svrshr_n_s16_m_imm_8",
            ),
            (test_aarch64_sve2_svrshr_n_s16_x, "test_aarch64_sve2_svrshr_n_s16_x"),
            (
                test_aarch64_sve2_svrshr_n_s16_x_imm_2,
                "test_aarch64_sve2_svrshr_n_s16_x_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_s16_x_imm_16,
                "test_aarch64_sve2_svrshr_n_s16_x_imm_16",
            ),
            (
                test_aarch64_sve2_svrshr_n_s16_x_imm_8,
                "test_aarch64_sve2_svrshr_n_s16_x_imm_8",
            ),
            (test_aarch64_sve2_svrshr_n_s16_z, "test_aarch64_sve2_svrshr_n_s16_z"),
            (
                test_aarch64_sve2_svrshr_n_s16_z_imm_2,
                "test_aarch64_sve2_svrshr_n_s16_z_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_s16_z_imm_16,
                "test_aarch64_sve2_svrshr_n_s16_z_imm_16",
            ),
            (
                test_aarch64_sve2_svrshr_n_s16_z_imm_8,
                "test_aarch64_sve2_svrshr_n_s16_z_imm_8",
            ),
            (test_aarch64_sve2_svrshr_n_s32_m, "test_aarch64_sve2_svrshr_n_s32_m"),
            (
                test_aarch64_sve2_svrshr_n_s32_m_imm_2,
                "test_aarch64_sve2_svrshr_n_s32_m_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_s32_m_imm_32,
                "test_aarch64_sve2_svrshr_n_s32_m_imm_32",
            ),
            (
                test_aarch64_sve2_svrshr_n_s32_m_imm_31,
                "test_aarch64_sve2_svrshr_n_s32_m_imm_31",
            ),
            (
                test_aarch64_sve2_svrshr_n_s32_m_imm_16,
                "test_aarch64_sve2_svrshr_n_s32_m_imm_16",
            ),
            (test_aarch64_sve2_svrshr_n_s32_x, "test_aarch64_sve2_svrshr_n_s32_x"),
            (
                test_aarch64_sve2_svrshr_n_s32_x_imm_2,
                "test_aarch64_sve2_svrshr_n_s32_x_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_s32_x_imm_32,
                "test_aarch64_sve2_svrshr_n_s32_x_imm_32",
            ),
            (
                test_aarch64_sve2_svrshr_n_s32_x_imm_31,
                "test_aarch64_sve2_svrshr_n_s32_x_imm_31",
            ),
            (
                test_aarch64_sve2_svrshr_n_s32_x_imm_16,
                "test_aarch64_sve2_svrshr_n_s32_x_imm_16",
            ),
            (test_aarch64_sve2_svrshr_n_s32_z, "test_aarch64_sve2_svrshr_n_s32_z"),
            (
                test_aarch64_sve2_svrshr_n_s32_z_imm_2,
                "test_aarch64_sve2_svrshr_n_s32_z_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_s32_z_imm_32,
                "test_aarch64_sve2_svrshr_n_s32_z_imm_32",
            ),
            (
                test_aarch64_sve2_svrshr_n_s32_z_imm_31,
                "test_aarch64_sve2_svrshr_n_s32_z_imm_31",
            ),
            (
                test_aarch64_sve2_svrshr_n_s32_z_imm_16,
                "test_aarch64_sve2_svrshr_n_s32_z_imm_16",
            ),
            (test_aarch64_sve2_svrshr_n_s64_m, "test_aarch64_sve2_svrshr_n_s64_m"),
            (
                test_aarch64_sve2_svrshr_n_s64_m_imm_2,
                "test_aarch64_sve2_svrshr_n_s64_m_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_s64_m_imm_64,
                "test_aarch64_sve2_svrshr_n_s64_m_imm_64",
            ),
            (
                test_aarch64_sve2_svrshr_n_s64_m_imm_31,
                "test_aarch64_sve2_svrshr_n_s64_m_imm_31",
            ),
            (
                test_aarch64_sve2_svrshr_n_s64_m_imm_32,
                "test_aarch64_sve2_svrshr_n_s64_m_imm_32",
            ),
            (test_aarch64_sve2_svrshr_n_s64_x, "test_aarch64_sve2_svrshr_n_s64_x"),
            (
                test_aarch64_sve2_svrshr_n_s64_x_imm_2,
                "test_aarch64_sve2_svrshr_n_s64_x_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_s64_x_imm_64,
                "test_aarch64_sve2_svrshr_n_s64_x_imm_64",
            ),
            (
                test_aarch64_sve2_svrshr_n_s64_x_imm_31,
                "test_aarch64_sve2_svrshr_n_s64_x_imm_31",
            ),
            (
                test_aarch64_sve2_svrshr_n_s64_x_imm_32,
                "test_aarch64_sve2_svrshr_n_s64_x_imm_32",
            ),
            (test_aarch64_sve2_svrshr_n_s64_z, "test_aarch64_sve2_svrshr_n_s64_z"),
            (
                test_aarch64_sve2_svrshr_n_s64_z_imm_2,
                "test_aarch64_sve2_svrshr_n_s64_z_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_s64_z_imm_64,
                "test_aarch64_sve2_svrshr_n_s64_z_imm_64",
            ),
            (
                test_aarch64_sve2_svrshr_n_s64_z_imm_31,
                "test_aarch64_sve2_svrshr_n_s64_z_imm_31",
            ),
            (
                test_aarch64_sve2_svrshr_n_s64_z_imm_32,
                "test_aarch64_sve2_svrshr_n_s64_z_imm_32",
            ),
            (test_aarch64_sve2_svrshr_n_u8_m, "test_aarch64_sve2_svrshr_n_u8_m"),
            (
                test_aarch64_sve2_svrshr_n_u8_m_imm_2,
                "test_aarch64_sve2_svrshr_n_u8_m_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_u8_m_imm_8,
                "test_aarch64_sve2_svrshr_n_u8_m_imm_8",
            ),
            (
                test_aarch64_sve2_svrshr_n_u8_m_imm_4,
                "test_aarch64_sve2_svrshr_n_u8_m_imm_4",
            ),
            (test_aarch64_sve2_svrshr_n_u8_x, "test_aarch64_sve2_svrshr_n_u8_x"),
            (
                test_aarch64_sve2_svrshr_n_u8_x_imm_2,
                "test_aarch64_sve2_svrshr_n_u8_x_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_u8_x_imm_8,
                "test_aarch64_sve2_svrshr_n_u8_x_imm_8",
            ),
            (
                test_aarch64_sve2_svrshr_n_u8_x_imm_4,
                "test_aarch64_sve2_svrshr_n_u8_x_imm_4",
            ),
            (test_aarch64_sve2_svrshr_n_u8_z, "test_aarch64_sve2_svrshr_n_u8_z"),
            (
                test_aarch64_sve2_svrshr_n_u8_z_imm_2,
                "test_aarch64_sve2_svrshr_n_u8_z_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_u8_z_imm_8,
                "test_aarch64_sve2_svrshr_n_u8_z_imm_8",
            ),
            (
                test_aarch64_sve2_svrshr_n_u8_z_imm_4,
                "test_aarch64_sve2_svrshr_n_u8_z_imm_4",
            ),
            (test_aarch64_sve2_svrshr_n_u16_m, "test_aarch64_sve2_svrshr_n_u16_m"),
            (
                test_aarch64_sve2_svrshr_n_u16_m_imm_2,
                "test_aarch64_sve2_svrshr_n_u16_m_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_u16_m_imm_16,
                "test_aarch64_sve2_svrshr_n_u16_m_imm_16",
            ),
            (
                test_aarch64_sve2_svrshr_n_u16_m_imm_8,
                "test_aarch64_sve2_svrshr_n_u16_m_imm_8",
            ),
            (test_aarch64_sve2_svrshr_n_u16_x, "test_aarch64_sve2_svrshr_n_u16_x"),
            (
                test_aarch64_sve2_svrshr_n_u16_x_imm_2,
                "test_aarch64_sve2_svrshr_n_u16_x_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_u16_x_imm_16,
                "test_aarch64_sve2_svrshr_n_u16_x_imm_16",
            ),
            (
                test_aarch64_sve2_svrshr_n_u16_x_imm_8,
                "test_aarch64_sve2_svrshr_n_u16_x_imm_8",
            ),
            (test_aarch64_sve2_svrshr_n_u16_z, "test_aarch64_sve2_svrshr_n_u16_z"),
            (
                test_aarch64_sve2_svrshr_n_u16_z_imm_2,
                "test_aarch64_sve2_svrshr_n_u16_z_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_u16_z_imm_16,
                "test_aarch64_sve2_svrshr_n_u16_z_imm_16",
            ),
            (
                test_aarch64_sve2_svrshr_n_u16_z_imm_8,
                "test_aarch64_sve2_svrshr_n_u16_z_imm_8",
            ),
            (test_aarch64_sve2_svrshr_n_u32_m, "test_aarch64_sve2_svrshr_n_u32_m"),
            (
                test_aarch64_sve2_svrshr_n_u32_m_imm_2,
                "test_aarch64_sve2_svrshr_n_u32_m_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_u32_m_imm_32,
                "test_aarch64_sve2_svrshr_n_u32_m_imm_32",
            ),
            (
                test_aarch64_sve2_svrshr_n_u32_m_imm_31,
                "test_aarch64_sve2_svrshr_n_u32_m_imm_31",
            ),
            (
                test_aarch64_sve2_svrshr_n_u32_m_imm_16,
                "test_aarch64_sve2_svrshr_n_u32_m_imm_16",
            ),
            (test_aarch64_sve2_svrshr_n_u32_x, "test_aarch64_sve2_svrshr_n_u32_x"),
            (
                test_aarch64_sve2_svrshr_n_u32_x_imm_2,
                "test_aarch64_sve2_svrshr_n_u32_x_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_u32_x_imm_32,
                "test_aarch64_sve2_svrshr_n_u32_x_imm_32",
            ),
            (
                test_aarch64_sve2_svrshr_n_u32_x_imm_31,
                "test_aarch64_sve2_svrshr_n_u32_x_imm_31",
            ),
            (
                test_aarch64_sve2_svrshr_n_u32_x_imm_16,
                "test_aarch64_sve2_svrshr_n_u32_x_imm_16",
            ),
            (test_aarch64_sve2_svrshr_n_u32_z, "test_aarch64_sve2_svrshr_n_u32_z"),
            (
                test_aarch64_sve2_svrshr_n_u32_z_imm_2,
                "test_aarch64_sve2_svrshr_n_u32_z_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_u32_z_imm_32,
                "test_aarch64_sve2_svrshr_n_u32_z_imm_32",
            ),
            (
                test_aarch64_sve2_svrshr_n_u32_z_imm_31,
                "test_aarch64_sve2_svrshr_n_u32_z_imm_31",
            ),
            (
                test_aarch64_sve2_svrshr_n_u32_z_imm_16,
                "test_aarch64_sve2_svrshr_n_u32_z_imm_16",
            ),
            (test_aarch64_sve2_svrshr_n_u64_m, "test_aarch64_sve2_svrshr_n_u64_m"),
            (
                test_aarch64_sve2_svrshr_n_u64_m_imm_2,
                "test_aarch64_sve2_svrshr_n_u64_m_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_u64_m_imm_64,
                "test_aarch64_sve2_svrshr_n_u64_m_imm_64",
            ),
            (
                test_aarch64_sve2_svrshr_n_u64_m_imm_31,
                "test_aarch64_sve2_svrshr_n_u64_m_imm_31",
            ),
            (
                test_aarch64_sve2_svrshr_n_u64_m_imm_32,
                "test_aarch64_sve2_svrshr_n_u64_m_imm_32",
            ),
            (test_aarch64_sve2_svrshr_n_u64_x, "test_aarch64_sve2_svrshr_n_u64_x"),
            (
                test_aarch64_sve2_svrshr_n_u64_x_imm_2,
                "test_aarch64_sve2_svrshr_n_u64_x_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_u64_x_imm_64,
                "test_aarch64_sve2_svrshr_n_u64_x_imm_64",
            ),
            (
                test_aarch64_sve2_svrshr_n_u64_x_imm_31,
                "test_aarch64_sve2_svrshr_n_u64_x_imm_31",
            ),
            (
                test_aarch64_sve2_svrshr_n_u64_x_imm_32,
                "test_aarch64_sve2_svrshr_n_u64_x_imm_32",
            ),
            (test_aarch64_sve2_svrshr_n_u64_z, "test_aarch64_sve2_svrshr_n_u64_z"),
            (
                test_aarch64_sve2_svrshr_n_u64_z_imm_2,
                "test_aarch64_sve2_svrshr_n_u64_z_imm_2",
            ),
            (
                test_aarch64_sve2_svrshr_n_u64_z_imm_64,
                "test_aarch64_sve2_svrshr_n_u64_z_imm_64",
            ),
            (
                test_aarch64_sve2_svrshr_n_u64_z_imm_31,
                "test_aarch64_sve2_svrshr_n_u64_z_imm_31",
            ),
            (
                test_aarch64_sve2_svrshr_n_u64_z_imm_32,
                "test_aarch64_sve2_svrshr_n_u64_z_imm_32",
            ),
            (test_aarch64_sve2_svrshrnb_n_s16, "test_aarch64_sve2_svrshrnb_n_s16"),
            (
                test_aarch64_sve2_svrshrnb_n_s16_imm_2,
                "test_aarch64_sve2_svrshrnb_n_s16_imm_2",
            ),
            (
                test_aarch64_sve2_svrshrnb_n_s16_imm_8,
                "test_aarch64_sve2_svrshrnb_n_s16_imm_8",
            ),
            (
                test_aarch64_sve2_svrshrnb_n_s16_imm_4,
                "test_aarch64_sve2_svrshrnb_n_s16_imm_4",
            ),
            (test_aarch64_sve2_svrshrnb_n_s32, "test_aarch64_sve2_svrshrnb_n_s32"),
            (
                test_aarch64_sve2_svrshrnb_n_s32_imm_2,
                "test_aarch64_sve2_svrshrnb_n_s32_imm_2",
            ),
            (
                test_aarch64_sve2_svrshrnb_n_s32_imm_16,
                "test_aarch64_sve2_svrshrnb_n_s32_imm_16",
            ),
            (
                test_aarch64_sve2_svrshrnb_n_s32_imm_8,
                "test_aarch64_sve2_svrshrnb_n_s32_imm_8",
            ),
            (test_aarch64_sve2_svrshrnb_n_s64, "test_aarch64_sve2_svrshrnb_n_s64"),
            (
                test_aarch64_sve2_svrshrnb_n_s64_imm_2,
                "test_aarch64_sve2_svrshrnb_n_s64_imm_2",
            ),
            (
                test_aarch64_sve2_svrshrnb_n_s64_imm_32,
                "test_aarch64_sve2_svrshrnb_n_s64_imm_32",
            ),
            (
                test_aarch64_sve2_svrshrnb_n_s64_imm_31,
                "test_aarch64_sve2_svrshrnb_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svrshrnb_n_s64_imm_16,
                "test_aarch64_sve2_svrshrnb_n_s64_imm_16",
            ),
            (test_aarch64_sve2_svrshrnb_n_u16, "test_aarch64_sve2_svrshrnb_n_u16"),
            (
                test_aarch64_sve2_svrshrnb_n_u16_imm_2,
                "test_aarch64_sve2_svrshrnb_n_u16_imm_2",
            ),
            (
                test_aarch64_sve2_svrshrnb_n_u16_imm_8,
                "test_aarch64_sve2_svrshrnb_n_u16_imm_8",
            ),
            (
                test_aarch64_sve2_svrshrnb_n_u16_imm_4,
                "test_aarch64_sve2_svrshrnb_n_u16_imm_4",
            ),
            (test_aarch64_sve2_svrshrnb_n_u32, "test_aarch64_sve2_svrshrnb_n_u32"),
            (
                test_aarch64_sve2_svrshrnb_n_u32_imm_2,
                "test_aarch64_sve2_svrshrnb_n_u32_imm_2",
            ),
            (
                test_aarch64_sve2_svrshrnb_n_u32_imm_16,
                "test_aarch64_sve2_svrshrnb_n_u32_imm_16",
            ),
            (
                test_aarch64_sve2_svrshrnb_n_u32_imm_8,
                "test_aarch64_sve2_svrshrnb_n_u32_imm_8",
            ),
            (test_aarch64_sve2_svrshrnb_n_u64, "test_aarch64_sve2_svrshrnb_n_u64"),
            (
                test_aarch64_sve2_svrshrnb_n_u64_imm_2,
                "test_aarch64_sve2_svrshrnb_n_u64_imm_2",
            ),
            (
                test_aarch64_sve2_svrshrnb_n_u64_imm_32,
                "test_aarch64_sve2_svrshrnb_n_u64_imm_32",
            ),
            (
                test_aarch64_sve2_svrshrnb_n_u64_imm_31,
                "test_aarch64_sve2_svrshrnb_n_u64_imm_31",
            ),
            (
                test_aarch64_sve2_svrshrnb_n_u64_imm_16,
                "test_aarch64_sve2_svrshrnb_n_u64_imm_16",
            ),
            (test_aarch64_sve2_svrshrnt_n_s16, "test_aarch64_sve2_svrshrnt_n_s16"),
            (
                test_aarch64_sve2_svrshrnt_n_s16_imm_2,
                "test_aarch64_sve2_svrshrnt_n_s16_imm_2",
            ),
            (
                test_aarch64_sve2_svrshrnt_n_s16_imm_8,
                "test_aarch64_sve2_svrshrnt_n_s16_imm_8",
            ),
            (
                test_aarch64_sve2_svrshrnt_n_s16_imm_4,
                "test_aarch64_sve2_svrshrnt_n_s16_imm_4",
            ),
            (test_aarch64_sve2_svrshrnt_n_s32, "test_aarch64_sve2_svrshrnt_n_s32"),
            (
                test_aarch64_sve2_svrshrnt_n_s32_imm_2,
                "test_aarch64_sve2_svrshrnt_n_s32_imm_2",
            ),
            (
                test_aarch64_sve2_svrshrnt_n_s32_imm_16,
                "test_aarch64_sve2_svrshrnt_n_s32_imm_16",
            ),
            (
                test_aarch64_sve2_svrshrnt_n_s32_imm_8,
                "test_aarch64_sve2_svrshrnt_n_s32_imm_8",
            ),
            (test_aarch64_sve2_svrshrnt_n_s64, "test_aarch64_sve2_svrshrnt_n_s64"),
            (
                test_aarch64_sve2_svrshrnt_n_s64_imm_2,
                "test_aarch64_sve2_svrshrnt_n_s64_imm_2",
            ),
            (
                test_aarch64_sve2_svrshrnt_n_s64_imm_32,
                "test_aarch64_sve2_svrshrnt_n_s64_imm_32",
            ),
            (
                test_aarch64_sve2_svrshrnt_n_s64_imm_31,
                "test_aarch64_sve2_svrshrnt_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svrshrnt_n_s64_imm_16,
                "test_aarch64_sve2_svrshrnt_n_s64_imm_16",
            ),
            (test_aarch64_sve2_svrshrnt_n_u16, "test_aarch64_sve2_svrshrnt_n_u16"),
            (
                test_aarch64_sve2_svrshrnt_n_u16_imm_2,
                "test_aarch64_sve2_svrshrnt_n_u16_imm_2",
            ),
            (
                test_aarch64_sve2_svrshrnt_n_u16_imm_8,
                "test_aarch64_sve2_svrshrnt_n_u16_imm_8",
            ),
            (
                test_aarch64_sve2_svrshrnt_n_u16_imm_4,
                "test_aarch64_sve2_svrshrnt_n_u16_imm_4",
            ),
            (test_aarch64_sve2_svrshrnt_n_u32, "test_aarch64_sve2_svrshrnt_n_u32"),
            (
                test_aarch64_sve2_svrshrnt_n_u32_imm_2,
                "test_aarch64_sve2_svrshrnt_n_u32_imm_2",
            ),
            (
                test_aarch64_sve2_svrshrnt_n_u32_imm_16,
                "test_aarch64_sve2_svrshrnt_n_u32_imm_16",
            ),
            (
                test_aarch64_sve2_svrshrnt_n_u32_imm_8,
                "test_aarch64_sve2_svrshrnt_n_u32_imm_8",
            ),
            (test_aarch64_sve2_svrshrnt_n_u64, "test_aarch64_sve2_svrshrnt_n_u64"),
            (
                test_aarch64_sve2_svrshrnt_n_u64_imm_2,
                "test_aarch64_sve2_svrshrnt_n_u64_imm_2",
            ),
            (
                test_aarch64_sve2_svrshrnt_n_u64_imm_32,
                "test_aarch64_sve2_svrshrnt_n_u64_imm_32",
            ),
            (
                test_aarch64_sve2_svrshrnt_n_u64_imm_31,
                "test_aarch64_sve2_svrshrnt_n_u64_imm_31",
            ),
            (
                test_aarch64_sve2_svrshrnt_n_u64_imm_16,
                "test_aarch64_sve2_svrshrnt_n_u64_imm_16",
            ),
            (test_aarch64_sve2_svrsqrte_u32_m, "test_aarch64_sve2_svrsqrte_u32_m"),
            (test_aarch64_sve2_svrsqrte_u32_x, "test_aarch64_sve2_svrsqrte_u32_x"),
            (test_aarch64_sve2_svrsqrte_u32_z, "test_aarch64_sve2_svrsqrte_u32_z"),
            (test_aarch64_sve2_svrsra_n_s8, "test_aarch64_sve2_svrsra_n_s8"),
            (
                test_aarch64_sve2_svrsra_n_s8_imm_2,
                "test_aarch64_sve2_svrsra_n_s8_imm_2",
            ),
            (
                test_aarch64_sve2_svrsra_n_s8_imm_8,
                "test_aarch64_sve2_svrsra_n_s8_imm_8",
            ),
            (
                test_aarch64_sve2_svrsra_n_s8_imm_4,
                "test_aarch64_sve2_svrsra_n_s8_imm_4",
            ),
            (test_aarch64_sve2_svrsra_n_s16, "test_aarch64_sve2_svrsra_n_s16"),
            (
                test_aarch64_sve2_svrsra_n_s16_imm_2,
                "test_aarch64_sve2_svrsra_n_s16_imm_2",
            ),
            (
                test_aarch64_sve2_svrsra_n_s16_imm_16,
                "test_aarch64_sve2_svrsra_n_s16_imm_16",
            ),
            (
                test_aarch64_sve2_svrsra_n_s16_imm_8,
                "test_aarch64_sve2_svrsra_n_s16_imm_8",
            ),
            (test_aarch64_sve2_svrsra_n_s32, "test_aarch64_sve2_svrsra_n_s32"),
            (
                test_aarch64_sve2_svrsra_n_s32_imm_2,
                "test_aarch64_sve2_svrsra_n_s32_imm_2",
            ),
            (
                test_aarch64_sve2_svrsra_n_s32_imm_32,
                "test_aarch64_sve2_svrsra_n_s32_imm_32",
            ),
            (
                test_aarch64_sve2_svrsra_n_s32_imm_31,
                "test_aarch64_sve2_svrsra_n_s32_imm_31",
            ),
            (
                test_aarch64_sve2_svrsra_n_s32_imm_16,
                "test_aarch64_sve2_svrsra_n_s32_imm_16",
            ),
            (test_aarch64_sve2_svrsra_n_s64, "test_aarch64_sve2_svrsra_n_s64"),
            (
                test_aarch64_sve2_svrsra_n_s64_imm_2,
                "test_aarch64_sve2_svrsra_n_s64_imm_2",
            ),
            (
                test_aarch64_sve2_svrsra_n_s64_imm_64,
                "test_aarch64_sve2_svrsra_n_s64_imm_64",
            ),
            (
                test_aarch64_sve2_svrsra_n_s64_imm_31,
                "test_aarch64_sve2_svrsra_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svrsra_n_s64_imm_32,
                "test_aarch64_sve2_svrsra_n_s64_imm_32",
            ),
            (test_aarch64_sve2_svrsra_n_u8, "test_aarch64_sve2_svrsra_n_u8"),
            (
                test_aarch64_sve2_svrsra_n_u8_imm_2,
                "test_aarch64_sve2_svrsra_n_u8_imm_2",
            ),
            (
                test_aarch64_sve2_svrsra_n_u8_imm_8,
                "test_aarch64_sve2_svrsra_n_u8_imm_8",
            ),
            (
                test_aarch64_sve2_svrsra_n_u8_imm_4,
                "test_aarch64_sve2_svrsra_n_u8_imm_4",
            ),
            (test_aarch64_sve2_svrsra_n_u16, "test_aarch64_sve2_svrsra_n_u16"),
            (
                test_aarch64_sve2_svrsra_n_u16_imm_2,
                "test_aarch64_sve2_svrsra_n_u16_imm_2",
            ),
            (
                test_aarch64_sve2_svrsra_n_u16_imm_16,
                "test_aarch64_sve2_svrsra_n_u16_imm_16",
            ),
            (
                test_aarch64_sve2_svrsra_n_u16_imm_8,
                "test_aarch64_sve2_svrsra_n_u16_imm_8",
            ),
            (test_aarch64_sve2_svrsra_n_u32, "test_aarch64_sve2_svrsra_n_u32"),
            (
                test_aarch64_sve2_svrsra_n_u32_imm_2,
                "test_aarch64_sve2_svrsra_n_u32_imm_2",
            ),
            (
                test_aarch64_sve2_svrsra_n_u32_imm_32,
                "test_aarch64_sve2_svrsra_n_u32_imm_32",
            ),
            (
                test_aarch64_sve2_svrsra_n_u32_imm_31,
                "test_aarch64_sve2_svrsra_n_u32_imm_31",
            ),
            (
                test_aarch64_sve2_svrsra_n_u32_imm_16,
                "test_aarch64_sve2_svrsra_n_u32_imm_16",
            ),
            (test_aarch64_sve2_svrsra_n_u64, "test_aarch64_sve2_svrsra_n_u64"),
            (
                test_aarch64_sve2_svrsra_n_u64_imm_2,
                "test_aarch64_sve2_svrsra_n_u64_imm_2",
            ),
            (
                test_aarch64_sve2_svrsra_n_u64_imm_64,
                "test_aarch64_sve2_svrsra_n_u64_imm_64",
            ),
            (
                test_aarch64_sve2_svrsra_n_u64_imm_31,
                "test_aarch64_sve2_svrsra_n_u64_imm_31",
            ),
            (
                test_aarch64_sve2_svrsra_n_u64_imm_32,
                "test_aarch64_sve2_svrsra_n_u64_imm_32",
            ),
            (test_aarch64_sve2_svrsubhnb_s16, "test_aarch64_sve2_svrsubhnb_s16"),
            (test_aarch64_sve2_svrsubhnb_n_s16, "test_aarch64_sve2_svrsubhnb_n_s16"),
            (test_aarch64_sve2_svrsubhnb_s32, "test_aarch64_sve2_svrsubhnb_s32"),
            (test_aarch64_sve2_svrsubhnb_n_s32, "test_aarch64_sve2_svrsubhnb_n_s32"),
            (test_aarch64_sve2_svrsubhnb_s64, "test_aarch64_sve2_svrsubhnb_s64"),
            (test_aarch64_sve2_svrsubhnb_n_s64, "test_aarch64_sve2_svrsubhnb_n_s64"),
            (test_aarch64_sve2_svrsubhnb_u16, "test_aarch64_sve2_svrsubhnb_u16"),
            (test_aarch64_sve2_svrsubhnb_n_u16, "test_aarch64_sve2_svrsubhnb_n_u16"),
            (test_aarch64_sve2_svrsubhnb_u32, "test_aarch64_sve2_svrsubhnb_u32"),
            (test_aarch64_sve2_svrsubhnb_n_u32, "test_aarch64_sve2_svrsubhnb_n_u32"),
            (test_aarch64_sve2_svrsubhnb_u64, "test_aarch64_sve2_svrsubhnb_u64"),
            (test_aarch64_sve2_svrsubhnb_n_u64, "test_aarch64_sve2_svrsubhnb_n_u64"),
            (test_aarch64_sve2_svrsubhnt_s16, "test_aarch64_sve2_svrsubhnt_s16"),
            (test_aarch64_sve2_svrsubhnt_n_s16, "test_aarch64_sve2_svrsubhnt_n_s16"),
            (test_aarch64_sve2_svrsubhnt_s32, "test_aarch64_sve2_svrsubhnt_s32"),
            (test_aarch64_sve2_svrsubhnt_n_s32, "test_aarch64_sve2_svrsubhnt_n_s32"),
            (test_aarch64_sve2_svrsubhnt_s64, "test_aarch64_sve2_svrsubhnt_s64"),
            (test_aarch64_sve2_svrsubhnt_n_s64, "test_aarch64_sve2_svrsubhnt_n_s64"),
            (test_aarch64_sve2_svrsubhnt_u16, "test_aarch64_sve2_svrsubhnt_u16"),
            (test_aarch64_sve2_svrsubhnt_n_u16, "test_aarch64_sve2_svrsubhnt_n_u16"),
            (test_aarch64_sve2_svrsubhnt_u32, "test_aarch64_sve2_svrsubhnt_u32"),
            (test_aarch64_sve2_svrsubhnt_n_u32, "test_aarch64_sve2_svrsubhnt_n_u32"),
            (test_aarch64_sve2_svrsubhnt_u64, "test_aarch64_sve2_svrsubhnt_u64"),
            (test_aarch64_sve2_svrsubhnt_n_u64, "test_aarch64_sve2_svrsubhnt_n_u64"),
            (test_aarch64_sve2_svsbclb_u32, "test_aarch64_sve2_svsbclb_u32"),
            (test_aarch64_sve2_svsbclb_n_u32, "test_aarch64_sve2_svsbclb_n_u32"),
            (test_aarch64_sve2_svsbclb_u64, "test_aarch64_sve2_svsbclb_u64"),
            (test_aarch64_sve2_svsbclb_n_u64, "test_aarch64_sve2_svsbclb_n_u64"),
            (test_aarch64_sve2_svsbclt_u32, "test_aarch64_sve2_svsbclt_u32"),
            (test_aarch64_sve2_svsbclt_n_u32, "test_aarch64_sve2_svsbclt_n_u32"),
            (test_aarch64_sve2_svsbclt_u64, "test_aarch64_sve2_svsbclt_u64"),
            (test_aarch64_sve2_svsbclt_n_u64, "test_aarch64_sve2_svsbclt_n_u64"),
            (test_aarch64_sve2_svshllb_n_s16, "test_aarch64_sve2_svshllb_n_s16"),
            (
                test_aarch64_sve2_svshllb_n_s16_imm_1,
                "test_aarch64_sve2_svshllb_n_s16_imm_1",
            ),
            (
                test_aarch64_sve2_svshllb_n_s16_imm_7,
                "test_aarch64_sve2_svshllb_n_s16_imm_7",
            ),
            (
                test_aarch64_sve2_svshllb_n_s16_imm_3,
                "test_aarch64_sve2_svshllb_n_s16_imm_3",
            ),
            (test_aarch64_sve2_svshllb_n_s32, "test_aarch64_sve2_svshllb_n_s32"),
            (
                test_aarch64_sve2_svshllb_n_s32_imm_1,
                "test_aarch64_sve2_svshllb_n_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svshllb_n_s32_imm_15,
                "test_aarch64_sve2_svshllb_n_s32_imm_15",
            ),
            (
                test_aarch64_sve2_svshllb_n_s32_imm_7,
                "test_aarch64_sve2_svshllb_n_s32_imm_7",
            ),
            (test_aarch64_sve2_svshllb_n_s64, "test_aarch64_sve2_svshllb_n_s64"),
            (
                test_aarch64_sve2_svshllb_n_s64_imm_1,
                "test_aarch64_sve2_svshllb_n_s64_imm_1",
            ),
            (
                test_aarch64_sve2_svshllb_n_s64_imm_31,
                "test_aarch64_sve2_svshllb_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svshllb_n_s64_imm_15,
                "test_aarch64_sve2_svshllb_n_s64_imm_15",
            ),
            (test_aarch64_sve2_svshllb_n_u16, "test_aarch64_sve2_svshllb_n_u16"),
            (
                test_aarch64_sve2_svshllb_n_u16_imm_1,
                "test_aarch64_sve2_svshllb_n_u16_imm_1",
            ),
            (
                test_aarch64_sve2_svshllb_n_u16_imm_7,
                "test_aarch64_sve2_svshllb_n_u16_imm_7",
            ),
            (
                test_aarch64_sve2_svshllb_n_u16_imm_3,
                "test_aarch64_sve2_svshllb_n_u16_imm_3",
            ),
            (test_aarch64_sve2_svshllb_n_u32, "test_aarch64_sve2_svshllb_n_u32"),
            (
                test_aarch64_sve2_svshllb_n_u32_imm_1,
                "test_aarch64_sve2_svshllb_n_u32_imm_1",
            ),
            (
                test_aarch64_sve2_svshllb_n_u32_imm_15,
                "test_aarch64_sve2_svshllb_n_u32_imm_15",
            ),
            (
                test_aarch64_sve2_svshllb_n_u32_imm_7,
                "test_aarch64_sve2_svshllb_n_u32_imm_7",
            ),
            (test_aarch64_sve2_svshllb_n_u64, "test_aarch64_sve2_svshllb_n_u64"),
            (
                test_aarch64_sve2_svshllb_n_u64_imm_1,
                "test_aarch64_sve2_svshllb_n_u64_imm_1",
            ),
            (
                test_aarch64_sve2_svshllb_n_u64_imm_31,
                "test_aarch64_sve2_svshllb_n_u64_imm_31",
            ),
            (
                test_aarch64_sve2_svshllb_n_u64_imm_15,
                "test_aarch64_sve2_svshllb_n_u64_imm_15",
            ),
            (test_aarch64_sve2_svshllt_n_s16, "test_aarch64_sve2_svshllt_n_s16"),
            (
                test_aarch64_sve2_svshllt_n_s16_imm_1,
                "test_aarch64_sve2_svshllt_n_s16_imm_1",
            ),
            (
                test_aarch64_sve2_svshllt_n_s16_imm_7,
                "test_aarch64_sve2_svshllt_n_s16_imm_7",
            ),
            (
                test_aarch64_sve2_svshllt_n_s16_imm_3,
                "test_aarch64_sve2_svshllt_n_s16_imm_3",
            ),
            (test_aarch64_sve2_svshllt_n_s32, "test_aarch64_sve2_svshllt_n_s32"),
            (
                test_aarch64_sve2_svshllt_n_s32_imm_1,
                "test_aarch64_sve2_svshllt_n_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svshllt_n_s32_imm_15,
                "test_aarch64_sve2_svshllt_n_s32_imm_15",
            ),
            (
                test_aarch64_sve2_svshllt_n_s32_imm_7,
                "test_aarch64_sve2_svshllt_n_s32_imm_7",
            ),
            (test_aarch64_sve2_svshllt_n_s64, "test_aarch64_sve2_svshllt_n_s64"),
            (
                test_aarch64_sve2_svshllt_n_s64_imm_1,
                "test_aarch64_sve2_svshllt_n_s64_imm_1",
            ),
            (
                test_aarch64_sve2_svshllt_n_s64_imm_31,
                "test_aarch64_sve2_svshllt_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svshllt_n_s64_imm_15,
                "test_aarch64_sve2_svshllt_n_s64_imm_15",
            ),
            (test_aarch64_sve2_svshllt_n_u16, "test_aarch64_sve2_svshllt_n_u16"),
            (
                test_aarch64_sve2_svshllt_n_u16_imm_1,
                "test_aarch64_sve2_svshllt_n_u16_imm_1",
            ),
            (
                test_aarch64_sve2_svshllt_n_u16_imm_7,
                "test_aarch64_sve2_svshllt_n_u16_imm_7",
            ),
            (
                test_aarch64_sve2_svshllt_n_u16_imm_3,
                "test_aarch64_sve2_svshllt_n_u16_imm_3",
            ),
            (test_aarch64_sve2_svshllt_n_u32, "test_aarch64_sve2_svshllt_n_u32"),
            (
                test_aarch64_sve2_svshllt_n_u32_imm_1,
                "test_aarch64_sve2_svshllt_n_u32_imm_1",
            ),
            (
                test_aarch64_sve2_svshllt_n_u32_imm_15,
                "test_aarch64_sve2_svshllt_n_u32_imm_15",
            ),
            (
                test_aarch64_sve2_svshllt_n_u32_imm_7,
                "test_aarch64_sve2_svshllt_n_u32_imm_7",
            ),
            (test_aarch64_sve2_svshllt_n_u64, "test_aarch64_sve2_svshllt_n_u64"),
            (
                test_aarch64_sve2_svshllt_n_u64_imm_1,
                "test_aarch64_sve2_svshllt_n_u64_imm_1",
            ),
            (
                test_aarch64_sve2_svshllt_n_u64_imm_31,
                "test_aarch64_sve2_svshllt_n_u64_imm_31",
            ),
            (
                test_aarch64_sve2_svshllt_n_u64_imm_15,
                "test_aarch64_sve2_svshllt_n_u64_imm_15",
            ),
            (test_aarch64_sve2_svshrnb_n_s16, "test_aarch64_sve2_svshrnb_n_s16"),
            (
                test_aarch64_sve2_svshrnb_n_s16_imm_2,
                "test_aarch64_sve2_svshrnb_n_s16_imm_2",
            ),
            (
                test_aarch64_sve2_svshrnb_n_s16_imm_8,
                "test_aarch64_sve2_svshrnb_n_s16_imm_8",
            ),
            (
                test_aarch64_sve2_svshrnb_n_s16_imm_4,
                "test_aarch64_sve2_svshrnb_n_s16_imm_4",
            ),
            (test_aarch64_sve2_svshrnb_n_s32, "test_aarch64_sve2_svshrnb_n_s32"),
            (
                test_aarch64_sve2_svshrnb_n_s32_imm_2,
                "test_aarch64_sve2_svshrnb_n_s32_imm_2",
            ),
            (
                test_aarch64_sve2_svshrnb_n_s32_imm_16,
                "test_aarch64_sve2_svshrnb_n_s32_imm_16",
            ),
            (
                test_aarch64_sve2_svshrnb_n_s32_imm_8,
                "test_aarch64_sve2_svshrnb_n_s32_imm_8",
            ),
            (test_aarch64_sve2_svshrnb_n_s64, "test_aarch64_sve2_svshrnb_n_s64"),
            (
                test_aarch64_sve2_svshrnb_n_s64_imm_2,
                "test_aarch64_sve2_svshrnb_n_s64_imm_2",
            ),
            (
                test_aarch64_sve2_svshrnb_n_s64_imm_32,
                "test_aarch64_sve2_svshrnb_n_s64_imm_32",
            ),
            (
                test_aarch64_sve2_svshrnb_n_s64_imm_31,
                "test_aarch64_sve2_svshrnb_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svshrnb_n_s64_imm_16,
                "test_aarch64_sve2_svshrnb_n_s64_imm_16",
            ),
            (test_aarch64_sve2_svshrnb_n_u16, "test_aarch64_sve2_svshrnb_n_u16"),
            (
                test_aarch64_sve2_svshrnb_n_u16_imm_2,
                "test_aarch64_sve2_svshrnb_n_u16_imm_2",
            ),
            (
                test_aarch64_sve2_svshrnb_n_u16_imm_8,
                "test_aarch64_sve2_svshrnb_n_u16_imm_8",
            ),
            (
                test_aarch64_sve2_svshrnb_n_u16_imm_4,
                "test_aarch64_sve2_svshrnb_n_u16_imm_4",
            ),
            (test_aarch64_sve2_svshrnb_n_u32, "test_aarch64_sve2_svshrnb_n_u32"),
            (
                test_aarch64_sve2_svshrnb_n_u32_imm_2,
                "test_aarch64_sve2_svshrnb_n_u32_imm_2",
            ),
            (
                test_aarch64_sve2_svshrnb_n_u32_imm_16,
                "test_aarch64_sve2_svshrnb_n_u32_imm_16",
            ),
            (
                test_aarch64_sve2_svshrnb_n_u32_imm_8,
                "test_aarch64_sve2_svshrnb_n_u32_imm_8",
            ),
            (test_aarch64_sve2_svshrnb_n_u64, "test_aarch64_sve2_svshrnb_n_u64"),
            (
                test_aarch64_sve2_svshrnb_n_u64_imm_2,
                "test_aarch64_sve2_svshrnb_n_u64_imm_2",
            ),
            (
                test_aarch64_sve2_svshrnb_n_u64_imm_32,
                "test_aarch64_sve2_svshrnb_n_u64_imm_32",
            ),
            (
                test_aarch64_sve2_svshrnb_n_u64_imm_31,
                "test_aarch64_sve2_svshrnb_n_u64_imm_31",
            ),
            (
                test_aarch64_sve2_svshrnb_n_u64_imm_16,
                "test_aarch64_sve2_svshrnb_n_u64_imm_16",
            ),
            (test_aarch64_sve2_svshrnt_n_s16, "test_aarch64_sve2_svshrnt_n_s16"),
            (
                test_aarch64_sve2_svshrnt_n_s16_imm_2,
                "test_aarch64_sve2_svshrnt_n_s16_imm_2",
            ),
            (
                test_aarch64_sve2_svshrnt_n_s16_imm_8,
                "test_aarch64_sve2_svshrnt_n_s16_imm_8",
            ),
            (
                test_aarch64_sve2_svshrnt_n_s16_imm_4,
                "test_aarch64_sve2_svshrnt_n_s16_imm_4",
            ),
            (test_aarch64_sve2_svshrnt_n_s32, "test_aarch64_sve2_svshrnt_n_s32"),
            (
                test_aarch64_sve2_svshrnt_n_s32_imm_2,
                "test_aarch64_sve2_svshrnt_n_s32_imm_2",
            ),
            (
                test_aarch64_sve2_svshrnt_n_s32_imm_16,
                "test_aarch64_sve2_svshrnt_n_s32_imm_16",
            ),
            (
                test_aarch64_sve2_svshrnt_n_s32_imm_8,
                "test_aarch64_sve2_svshrnt_n_s32_imm_8",
            ),
            (test_aarch64_sve2_svshrnt_n_s64, "test_aarch64_sve2_svshrnt_n_s64"),
            (
                test_aarch64_sve2_svshrnt_n_s64_imm_2,
                "test_aarch64_sve2_svshrnt_n_s64_imm_2",
            ),
            (
                test_aarch64_sve2_svshrnt_n_s64_imm_32,
                "test_aarch64_sve2_svshrnt_n_s64_imm_32",
            ),
            (
                test_aarch64_sve2_svshrnt_n_s64_imm_31,
                "test_aarch64_sve2_svshrnt_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svshrnt_n_s64_imm_16,
                "test_aarch64_sve2_svshrnt_n_s64_imm_16",
            ),
            (test_aarch64_sve2_svshrnt_n_u16, "test_aarch64_sve2_svshrnt_n_u16"),
            (
                test_aarch64_sve2_svshrnt_n_u16_imm_2,
                "test_aarch64_sve2_svshrnt_n_u16_imm_2",
            ),
            (
                test_aarch64_sve2_svshrnt_n_u16_imm_8,
                "test_aarch64_sve2_svshrnt_n_u16_imm_8",
            ),
            (
                test_aarch64_sve2_svshrnt_n_u16_imm_4,
                "test_aarch64_sve2_svshrnt_n_u16_imm_4",
            ),
            (test_aarch64_sve2_svshrnt_n_u32, "test_aarch64_sve2_svshrnt_n_u32"),
            (
                test_aarch64_sve2_svshrnt_n_u32_imm_2,
                "test_aarch64_sve2_svshrnt_n_u32_imm_2",
            ),
            (
                test_aarch64_sve2_svshrnt_n_u32_imm_16,
                "test_aarch64_sve2_svshrnt_n_u32_imm_16",
            ),
            (
                test_aarch64_sve2_svshrnt_n_u32_imm_8,
                "test_aarch64_sve2_svshrnt_n_u32_imm_8",
            ),
            (test_aarch64_sve2_svshrnt_n_u64, "test_aarch64_sve2_svshrnt_n_u64"),
            (
                test_aarch64_sve2_svshrnt_n_u64_imm_2,
                "test_aarch64_sve2_svshrnt_n_u64_imm_2",
            ),
            (
                test_aarch64_sve2_svshrnt_n_u64_imm_32,
                "test_aarch64_sve2_svshrnt_n_u64_imm_32",
            ),
            (
                test_aarch64_sve2_svshrnt_n_u64_imm_31,
                "test_aarch64_sve2_svshrnt_n_u64_imm_31",
            ),
            (
                test_aarch64_sve2_svshrnt_n_u64_imm_16,
                "test_aarch64_sve2_svshrnt_n_u64_imm_16",
            ),
            (test_aarch64_sve2_svsli_n_s8, "test_aarch64_sve2_svsli_n_s8"),
            (test_aarch64_sve2_svsli_n_s8_imm_1, "test_aarch64_sve2_svsli_n_s8_imm_1"),
            (test_aarch64_sve2_svsli_n_s8_imm_7, "test_aarch64_sve2_svsli_n_s8_imm_7"),
            (test_aarch64_sve2_svsli_n_s8_imm_3, "test_aarch64_sve2_svsli_n_s8_imm_3"),
            (test_aarch64_sve2_svsli_n_s16, "test_aarch64_sve2_svsli_n_s16"),
            (
                test_aarch64_sve2_svsli_n_s16_imm_1,
                "test_aarch64_sve2_svsli_n_s16_imm_1",
            ),
            (
                test_aarch64_sve2_svsli_n_s16_imm_15,
                "test_aarch64_sve2_svsli_n_s16_imm_15",
            ),
            (
                test_aarch64_sve2_svsli_n_s16_imm_7,
                "test_aarch64_sve2_svsli_n_s16_imm_7",
            ),
            (test_aarch64_sve2_svsli_n_s32, "test_aarch64_sve2_svsli_n_s32"),
            (
                test_aarch64_sve2_svsli_n_s32_imm_1,
                "test_aarch64_sve2_svsli_n_s32_imm_1",
            ),
            (
                test_aarch64_sve2_svsli_n_s32_imm_31,
                "test_aarch64_sve2_svsli_n_s32_imm_31",
            ),
            (
                test_aarch64_sve2_svsli_n_s32_imm_15,
                "test_aarch64_sve2_svsli_n_s32_imm_15",
            ),
            (test_aarch64_sve2_svsli_n_s64, "test_aarch64_sve2_svsli_n_s64"),
            (
                test_aarch64_sve2_svsli_n_s64_imm_1,
                "test_aarch64_sve2_svsli_n_s64_imm_1",
            ),
            (
                test_aarch64_sve2_svsli_n_s64_imm_63,
                "test_aarch64_sve2_svsli_n_s64_imm_63",
            ),
            (
                test_aarch64_sve2_svsli_n_s64_imm_31,
                "test_aarch64_sve2_svsli_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svsli_n_s64_imm_32,
                "test_aarch64_sve2_svsli_n_s64_imm_32",
            ),
            (test_aarch64_sve2_svsli_n_u8, "test_aarch64_sve2_svsli_n_u8"),
            (test_aarch64_sve2_svsli_n_u8_imm_1, "test_aarch64_sve2_svsli_n_u8_imm_1"),
            (test_aarch64_sve2_svsli_n_u8_imm_7, "test_aarch64_sve2_svsli_n_u8_imm_7"),
            (test_aarch64_sve2_svsli_n_u8_imm_3, "test_aarch64_sve2_svsli_n_u8_imm_3"),
            (test_aarch64_sve2_svsli_n_u16, "test_aarch64_sve2_svsli_n_u16"),
            (
                test_aarch64_sve2_svsli_n_u16_imm_1,
                "test_aarch64_sve2_svsli_n_u16_imm_1",
            ),
            (
                test_aarch64_sve2_svsli_n_u16_imm_15,
                "test_aarch64_sve2_svsli_n_u16_imm_15",
            ),
            (
                test_aarch64_sve2_svsli_n_u16_imm_7,
                "test_aarch64_sve2_svsli_n_u16_imm_7",
            ),
            (test_aarch64_sve2_svsli_n_u32, "test_aarch64_sve2_svsli_n_u32"),
            (
                test_aarch64_sve2_svsli_n_u32_imm_1,
                "test_aarch64_sve2_svsli_n_u32_imm_1",
            ),
            (
                test_aarch64_sve2_svsli_n_u32_imm_31,
                "test_aarch64_sve2_svsli_n_u32_imm_31",
            ),
            (
                test_aarch64_sve2_svsli_n_u32_imm_15,
                "test_aarch64_sve2_svsli_n_u32_imm_15",
            ),
            (test_aarch64_sve2_svsli_n_u64, "test_aarch64_sve2_svsli_n_u64"),
            (
                test_aarch64_sve2_svsli_n_u64_imm_1,
                "test_aarch64_sve2_svsli_n_u64_imm_1",
            ),
            (
                test_aarch64_sve2_svsli_n_u64_imm_63,
                "test_aarch64_sve2_svsli_n_u64_imm_63",
            ),
            (
                test_aarch64_sve2_svsli_n_u64_imm_31,
                "test_aarch64_sve2_svsli_n_u64_imm_31",
            ),
            (
                test_aarch64_sve2_svsli_n_u64_imm_32,
                "test_aarch64_sve2_svsli_n_u64_imm_32",
            ),
            (test_aarch64_sve2_svsm4e_u32, "test_aarch64_sve2_svsm4e_u32"),
            (test_aarch64_sve2_svsm4ekey_u32, "test_aarch64_sve2_svsm4ekey_u32"),
            (test_aarch64_sve2_svsqadd_u8_m, "test_aarch64_sve2_svsqadd_u8_m"),
            (test_aarch64_sve2_svsqadd_n_u8_m, "test_aarch64_sve2_svsqadd_n_u8_m"),
            (test_aarch64_sve2_svsqadd_u8_x, "test_aarch64_sve2_svsqadd_u8_x"),
            (test_aarch64_sve2_svsqadd_n_u8_x, "test_aarch64_sve2_svsqadd_n_u8_x"),
            (test_aarch64_sve2_svsqadd_u8_z, "test_aarch64_sve2_svsqadd_u8_z"),
            (test_aarch64_sve2_svsqadd_n_u8_z, "test_aarch64_sve2_svsqadd_n_u8_z"),
            (test_aarch64_sve2_svsqadd_u16_m, "test_aarch64_sve2_svsqadd_u16_m"),
            (test_aarch64_sve2_svsqadd_n_u16_m, "test_aarch64_sve2_svsqadd_n_u16_m"),
            (test_aarch64_sve2_svsqadd_u16_x, "test_aarch64_sve2_svsqadd_u16_x"),
            (test_aarch64_sve2_svsqadd_n_u16_x, "test_aarch64_sve2_svsqadd_n_u16_x"),
            (test_aarch64_sve2_svsqadd_u16_z, "test_aarch64_sve2_svsqadd_u16_z"),
            (test_aarch64_sve2_svsqadd_n_u16_z, "test_aarch64_sve2_svsqadd_n_u16_z"),
            (test_aarch64_sve2_svsqadd_u32_m, "test_aarch64_sve2_svsqadd_u32_m"),
            (test_aarch64_sve2_svsqadd_n_u32_m, "test_aarch64_sve2_svsqadd_n_u32_m"),
            (test_aarch64_sve2_svsqadd_u32_x, "test_aarch64_sve2_svsqadd_u32_x"),
            (test_aarch64_sve2_svsqadd_n_u32_x, "test_aarch64_sve2_svsqadd_n_u32_x"),
            (test_aarch64_sve2_svsqadd_u32_z, "test_aarch64_sve2_svsqadd_u32_z"),
            (test_aarch64_sve2_svsqadd_n_u32_z, "test_aarch64_sve2_svsqadd_n_u32_z"),
            (test_aarch64_sve2_svsqadd_u64_m, "test_aarch64_sve2_svsqadd_u64_m"),
            (test_aarch64_sve2_svsqadd_n_u64_m, "test_aarch64_sve2_svsqadd_n_u64_m"),
            (test_aarch64_sve2_svsqadd_u64_x, "test_aarch64_sve2_svsqadd_u64_x"),
            (test_aarch64_sve2_svsqadd_n_u64_x, "test_aarch64_sve2_svsqadd_n_u64_x"),
            (test_aarch64_sve2_svsqadd_u64_z, "test_aarch64_sve2_svsqadd_u64_z"),
            (test_aarch64_sve2_svsqadd_n_u64_z, "test_aarch64_sve2_svsqadd_n_u64_z"),
            (test_aarch64_sve2_svsra_n_s8, "test_aarch64_sve2_svsra_n_s8"),
            (test_aarch64_sve2_svsra_n_s8_imm_2, "test_aarch64_sve2_svsra_n_s8_imm_2"),
            (test_aarch64_sve2_svsra_n_s8_imm_8, "test_aarch64_sve2_svsra_n_s8_imm_8"),
            (test_aarch64_sve2_svsra_n_s8_imm_4, "test_aarch64_sve2_svsra_n_s8_imm_4"),
            (test_aarch64_sve2_svsra_n_s16, "test_aarch64_sve2_svsra_n_s16"),
            (
                test_aarch64_sve2_svsra_n_s16_imm_2,
                "test_aarch64_sve2_svsra_n_s16_imm_2",
            ),
            (
                test_aarch64_sve2_svsra_n_s16_imm_16,
                "test_aarch64_sve2_svsra_n_s16_imm_16",
            ),
            (
                test_aarch64_sve2_svsra_n_s16_imm_8,
                "test_aarch64_sve2_svsra_n_s16_imm_8",
            ),
            (test_aarch64_sve2_svsra_n_s32, "test_aarch64_sve2_svsra_n_s32"),
            (
                test_aarch64_sve2_svsra_n_s32_imm_2,
                "test_aarch64_sve2_svsra_n_s32_imm_2",
            ),
            (
                test_aarch64_sve2_svsra_n_s32_imm_32,
                "test_aarch64_sve2_svsra_n_s32_imm_32",
            ),
            (
                test_aarch64_sve2_svsra_n_s32_imm_31,
                "test_aarch64_sve2_svsra_n_s32_imm_31",
            ),
            (
                test_aarch64_sve2_svsra_n_s32_imm_16,
                "test_aarch64_sve2_svsra_n_s32_imm_16",
            ),
            (test_aarch64_sve2_svsra_n_s64, "test_aarch64_sve2_svsra_n_s64"),
            (
                test_aarch64_sve2_svsra_n_s64_imm_2,
                "test_aarch64_sve2_svsra_n_s64_imm_2",
            ),
            (
                test_aarch64_sve2_svsra_n_s64_imm_64,
                "test_aarch64_sve2_svsra_n_s64_imm_64",
            ),
            (
                test_aarch64_sve2_svsra_n_s64_imm_31,
                "test_aarch64_sve2_svsra_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svsra_n_s64_imm_32,
                "test_aarch64_sve2_svsra_n_s64_imm_32",
            ),
            (test_aarch64_sve2_svsra_n_u8, "test_aarch64_sve2_svsra_n_u8"),
            (test_aarch64_sve2_svsra_n_u8_imm_2, "test_aarch64_sve2_svsra_n_u8_imm_2"),
            (test_aarch64_sve2_svsra_n_u8_imm_8, "test_aarch64_sve2_svsra_n_u8_imm_8"),
            (test_aarch64_sve2_svsra_n_u8_imm_4, "test_aarch64_sve2_svsra_n_u8_imm_4"),
            (test_aarch64_sve2_svsra_n_u16, "test_aarch64_sve2_svsra_n_u16"),
            (
                test_aarch64_sve2_svsra_n_u16_imm_2,
                "test_aarch64_sve2_svsra_n_u16_imm_2",
            ),
            (
                test_aarch64_sve2_svsra_n_u16_imm_16,
                "test_aarch64_sve2_svsra_n_u16_imm_16",
            ),
            (
                test_aarch64_sve2_svsra_n_u16_imm_8,
                "test_aarch64_sve2_svsra_n_u16_imm_8",
            ),
            (test_aarch64_sve2_svsra_n_u32, "test_aarch64_sve2_svsra_n_u32"),
            (
                test_aarch64_sve2_svsra_n_u32_imm_2,
                "test_aarch64_sve2_svsra_n_u32_imm_2",
            ),
            (
                test_aarch64_sve2_svsra_n_u32_imm_32,
                "test_aarch64_sve2_svsra_n_u32_imm_32",
            ),
            (
                test_aarch64_sve2_svsra_n_u32_imm_31,
                "test_aarch64_sve2_svsra_n_u32_imm_31",
            ),
            (
                test_aarch64_sve2_svsra_n_u32_imm_16,
                "test_aarch64_sve2_svsra_n_u32_imm_16",
            ),
            (test_aarch64_sve2_svsra_n_u64, "test_aarch64_sve2_svsra_n_u64"),
            (
                test_aarch64_sve2_svsra_n_u64_imm_2,
                "test_aarch64_sve2_svsra_n_u64_imm_2",
            ),
            (
                test_aarch64_sve2_svsra_n_u64_imm_64,
                "test_aarch64_sve2_svsra_n_u64_imm_64",
            ),
            (
                test_aarch64_sve2_svsra_n_u64_imm_31,
                "test_aarch64_sve2_svsra_n_u64_imm_31",
            ),
            (
                test_aarch64_sve2_svsra_n_u64_imm_32,
                "test_aarch64_sve2_svsra_n_u64_imm_32",
            ),
            (test_aarch64_sve2_svsri_n_s8, "test_aarch64_sve2_svsri_n_s8"),
            (test_aarch64_sve2_svsri_n_s8_imm_2, "test_aarch64_sve2_svsri_n_s8_imm_2"),
            (test_aarch64_sve2_svsri_n_s8_imm_8, "test_aarch64_sve2_svsri_n_s8_imm_8"),
            (test_aarch64_sve2_svsri_n_s8_imm_4, "test_aarch64_sve2_svsri_n_s8_imm_4"),
            (test_aarch64_sve2_svsri_n_s16, "test_aarch64_sve2_svsri_n_s16"),
            (
                test_aarch64_sve2_svsri_n_s16_imm_2,
                "test_aarch64_sve2_svsri_n_s16_imm_2",
            ),
            (
                test_aarch64_sve2_svsri_n_s16_imm_16,
                "test_aarch64_sve2_svsri_n_s16_imm_16",
            ),
            (
                test_aarch64_sve2_svsri_n_s16_imm_8,
                "test_aarch64_sve2_svsri_n_s16_imm_8",
            ),
            (test_aarch64_sve2_svsri_n_s32, "test_aarch64_sve2_svsri_n_s32"),
            (
                test_aarch64_sve2_svsri_n_s32_imm_2,
                "test_aarch64_sve2_svsri_n_s32_imm_2",
            ),
            (
                test_aarch64_sve2_svsri_n_s32_imm_32,
                "test_aarch64_sve2_svsri_n_s32_imm_32",
            ),
            (
                test_aarch64_sve2_svsri_n_s32_imm_31,
                "test_aarch64_sve2_svsri_n_s32_imm_31",
            ),
            (
                test_aarch64_sve2_svsri_n_s32_imm_16,
                "test_aarch64_sve2_svsri_n_s32_imm_16",
            ),
            (test_aarch64_sve2_svsri_n_s64, "test_aarch64_sve2_svsri_n_s64"),
            (
                test_aarch64_sve2_svsri_n_s64_imm_2,
                "test_aarch64_sve2_svsri_n_s64_imm_2",
            ),
            (
                test_aarch64_sve2_svsri_n_s64_imm_64,
                "test_aarch64_sve2_svsri_n_s64_imm_64",
            ),
            (
                test_aarch64_sve2_svsri_n_s64_imm_31,
                "test_aarch64_sve2_svsri_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svsri_n_s64_imm_32,
                "test_aarch64_sve2_svsri_n_s64_imm_32",
            ),
            (test_aarch64_sve2_svsri_n_u8, "test_aarch64_sve2_svsri_n_u8"),
            (test_aarch64_sve2_svsri_n_u8_imm_2, "test_aarch64_sve2_svsri_n_u8_imm_2"),
            (test_aarch64_sve2_svsri_n_u8_imm_8, "test_aarch64_sve2_svsri_n_u8_imm_8"),
            (test_aarch64_sve2_svsri_n_u8_imm_4, "test_aarch64_sve2_svsri_n_u8_imm_4"),
            (test_aarch64_sve2_svsri_n_u16, "test_aarch64_sve2_svsri_n_u16"),
            (
                test_aarch64_sve2_svsri_n_u16_imm_2,
                "test_aarch64_sve2_svsri_n_u16_imm_2",
            ),
            (
                test_aarch64_sve2_svsri_n_u16_imm_16,
                "test_aarch64_sve2_svsri_n_u16_imm_16",
            ),
            (
                test_aarch64_sve2_svsri_n_u16_imm_8,
                "test_aarch64_sve2_svsri_n_u16_imm_8",
            ),
            (test_aarch64_sve2_svsri_n_u32, "test_aarch64_sve2_svsri_n_u32"),
            (
                test_aarch64_sve2_svsri_n_u32_imm_2,
                "test_aarch64_sve2_svsri_n_u32_imm_2",
            ),
            (
                test_aarch64_sve2_svsri_n_u32_imm_32,
                "test_aarch64_sve2_svsri_n_u32_imm_32",
            ),
            (
                test_aarch64_sve2_svsri_n_u32_imm_31,
                "test_aarch64_sve2_svsri_n_u32_imm_31",
            ),
            (
                test_aarch64_sve2_svsri_n_u32_imm_16,
                "test_aarch64_sve2_svsri_n_u32_imm_16",
            ),
            (test_aarch64_sve2_svsri_n_u64, "test_aarch64_sve2_svsri_n_u64"),
            (
                test_aarch64_sve2_svsri_n_u64_imm_2,
                "test_aarch64_sve2_svsri_n_u64_imm_2",
            ),
            (
                test_aarch64_sve2_svsri_n_u64_imm_64,
                "test_aarch64_sve2_svsri_n_u64_imm_64",
            ),
            (
                test_aarch64_sve2_svsri_n_u64_imm_31,
                "test_aarch64_sve2_svsri_n_u64_imm_31",
            ),
            (
                test_aarch64_sve2_svsri_n_u64_imm_32,
                "test_aarch64_sve2_svsri_n_u64_imm_32",
            ),
            (test_aarch64_sve2_svsubhnb_s16, "test_aarch64_sve2_svsubhnb_s16"),
            (test_aarch64_sve2_svsubhnb_n_s16, "test_aarch64_sve2_svsubhnb_n_s16"),
            (test_aarch64_sve2_svsubhnb_s32, "test_aarch64_sve2_svsubhnb_s32"),
            (test_aarch64_sve2_svsubhnb_n_s32, "test_aarch64_sve2_svsubhnb_n_s32"),
            (test_aarch64_sve2_svsubhnb_s64, "test_aarch64_sve2_svsubhnb_s64"),
            (test_aarch64_sve2_svsubhnb_n_s64, "test_aarch64_sve2_svsubhnb_n_s64"),
            (test_aarch64_sve2_svsubhnb_u16, "test_aarch64_sve2_svsubhnb_u16"),
            (test_aarch64_sve2_svsubhnb_n_u16, "test_aarch64_sve2_svsubhnb_n_u16"),
            (test_aarch64_sve2_svsubhnb_u32, "test_aarch64_sve2_svsubhnb_u32"),
            (test_aarch64_sve2_svsubhnb_n_u32, "test_aarch64_sve2_svsubhnb_n_u32"),
            (test_aarch64_sve2_svsubhnb_u64, "test_aarch64_sve2_svsubhnb_u64"),
            (test_aarch64_sve2_svsubhnb_n_u64, "test_aarch64_sve2_svsubhnb_n_u64"),
            (test_aarch64_sve2_svsubhnt_s16, "test_aarch64_sve2_svsubhnt_s16"),
            (test_aarch64_sve2_svsubhnt_n_s16, "test_aarch64_sve2_svsubhnt_n_s16"),
            (test_aarch64_sve2_svsubhnt_s32, "test_aarch64_sve2_svsubhnt_s32"),
            (test_aarch64_sve2_svsubhnt_n_s32, "test_aarch64_sve2_svsubhnt_n_s32"),
            (test_aarch64_sve2_svsubhnt_s64, "test_aarch64_sve2_svsubhnt_s64"),
            (test_aarch64_sve2_svsubhnt_n_s64, "test_aarch64_sve2_svsubhnt_n_s64"),
            (test_aarch64_sve2_svsubhnt_u16, "test_aarch64_sve2_svsubhnt_u16"),
            (test_aarch64_sve2_svsubhnt_n_u16, "test_aarch64_sve2_svsubhnt_n_u16"),
            (test_aarch64_sve2_svsubhnt_u32, "test_aarch64_sve2_svsubhnt_u32"),
            (test_aarch64_sve2_svsubhnt_n_u32, "test_aarch64_sve2_svsubhnt_n_u32"),
            (test_aarch64_sve2_svsubhnt_u64, "test_aarch64_sve2_svsubhnt_u64"),
            (test_aarch64_sve2_svsubhnt_n_u64, "test_aarch64_sve2_svsubhnt_n_u64"),
            (test_aarch64_sve2_svsublb_s16, "test_aarch64_sve2_svsublb_s16"),
            (test_aarch64_sve2_svsublb_n_s16, "test_aarch64_sve2_svsublb_n_s16"),
            (test_aarch64_sve2_svsublb_s32, "test_aarch64_sve2_svsublb_s32"),
            (test_aarch64_sve2_svsublb_n_s32, "test_aarch64_sve2_svsublb_n_s32"),
            (test_aarch64_sve2_svsublb_s64, "test_aarch64_sve2_svsublb_s64"),
            (test_aarch64_sve2_svsublb_n_s64, "test_aarch64_sve2_svsublb_n_s64"),
            (test_aarch64_sve2_svsublb_u16, "test_aarch64_sve2_svsublb_u16"),
            (test_aarch64_sve2_svsublb_n_u16, "test_aarch64_sve2_svsublb_n_u16"),
            (test_aarch64_sve2_svsublb_u32, "test_aarch64_sve2_svsublb_u32"),
            (test_aarch64_sve2_svsublb_n_u32, "test_aarch64_sve2_svsublb_n_u32"),
            (test_aarch64_sve2_svsublb_u64, "test_aarch64_sve2_svsublb_u64"),
            (test_aarch64_sve2_svsublb_n_u64, "test_aarch64_sve2_svsublb_n_u64"),
            (test_aarch64_sve2_svsublbt_s16, "test_aarch64_sve2_svsublbt_s16"),
            (test_aarch64_sve2_svsublbt_n_s16, "test_aarch64_sve2_svsublbt_n_s16"),
            (test_aarch64_sve2_svsublbt_s32, "test_aarch64_sve2_svsublbt_s32"),
            (test_aarch64_sve2_svsublbt_n_s32, "test_aarch64_sve2_svsublbt_n_s32"),
            (test_aarch64_sve2_svsublbt_s64, "test_aarch64_sve2_svsublbt_s64"),
            (test_aarch64_sve2_svsublbt_n_s64, "test_aarch64_sve2_svsublbt_n_s64"),
            (test_aarch64_sve2_svsublt_s16, "test_aarch64_sve2_svsublt_s16"),
            (test_aarch64_sve2_svsublt_n_s16, "test_aarch64_sve2_svsublt_n_s16"),
            (test_aarch64_sve2_svsublt_s32, "test_aarch64_sve2_svsublt_s32"),
            (test_aarch64_sve2_svsublt_n_s32, "test_aarch64_sve2_svsublt_n_s32"),
            (test_aarch64_sve2_svsublt_s64, "test_aarch64_sve2_svsublt_s64"),
            (test_aarch64_sve2_svsublt_n_s64, "test_aarch64_sve2_svsublt_n_s64"),
            (test_aarch64_sve2_svsublt_u16, "test_aarch64_sve2_svsublt_u16"),
            (test_aarch64_sve2_svsublt_n_u16, "test_aarch64_sve2_svsublt_n_u16"),
            (test_aarch64_sve2_svsublt_u32, "test_aarch64_sve2_svsublt_u32"),
            (test_aarch64_sve2_svsublt_n_u32, "test_aarch64_sve2_svsublt_n_u32"),
            (test_aarch64_sve2_svsublt_u64, "test_aarch64_sve2_svsublt_u64"),
            (test_aarch64_sve2_svsublt_n_u64, "test_aarch64_sve2_svsublt_n_u64"),
            (test_aarch64_sve2_svsubltb_s16, "test_aarch64_sve2_svsubltb_s16"),
            (test_aarch64_sve2_svsubltb_n_s16, "test_aarch64_sve2_svsubltb_n_s16"),
            (test_aarch64_sve2_svsubltb_s32, "test_aarch64_sve2_svsubltb_s32"),
            (test_aarch64_sve2_svsubltb_n_s32, "test_aarch64_sve2_svsubltb_n_s32"),
            (test_aarch64_sve2_svsubltb_s64, "test_aarch64_sve2_svsubltb_s64"),
            (test_aarch64_sve2_svsubltb_n_s64, "test_aarch64_sve2_svsubltb_n_s64"),
            (test_aarch64_sve2_svsubwb_s16, "test_aarch64_sve2_svsubwb_s16"),
            (test_aarch64_sve2_svsubwb_n_s16, "test_aarch64_sve2_svsubwb_n_s16"),
            (test_aarch64_sve2_svsubwb_s32, "test_aarch64_sve2_svsubwb_s32"),
            (test_aarch64_sve2_svsubwb_n_s32, "test_aarch64_sve2_svsubwb_n_s32"),
            (test_aarch64_sve2_svsubwb_s64, "test_aarch64_sve2_svsubwb_s64"),
            (test_aarch64_sve2_svsubwb_n_s64, "test_aarch64_sve2_svsubwb_n_s64"),
            (test_aarch64_sve2_svsubwb_u16, "test_aarch64_sve2_svsubwb_u16"),
            (test_aarch64_sve2_svsubwb_n_u16, "test_aarch64_sve2_svsubwb_n_u16"),
            (test_aarch64_sve2_svsubwb_u32, "test_aarch64_sve2_svsubwb_u32"),
            (test_aarch64_sve2_svsubwb_n_u32, "test_aarch64_sve2_svsubwb_n_u32"),
            (test_aarch64_sve2_svsubwb_u64, "test_aarch64_sve2_svsubwb_u64"),
            (test_aarch64_sve2_svsubwb_n_u64, "test_aarch64_sve2_svsubwb_n_u64"),
            (test_aarch64_sve2_svsubwt_s16, "test_aarch64_sve2_svsubwt_s16"),
            (test_aarch64_sve2_svsubwt_n_s16, "test_aarch64_sve2_svsubwt_n_s16"),
            (test_aarch64_sve2_svsubwt_s32, "test_aarch64_sve2_svsubwt_s32"),
            (test_aarch64_sve2_svsubwt_n_s32, "test_aarch64_sve2_svsubwt_n_s32"),
            (test_aarch64_sve2_svsubwt_s64, "test_aarch64_sve2_svsubwt_s64"),
            (test_aarch64_sve2_svsubwt_n_s64, "test_aarch64_sve2_svsubwt_n_s64"),
            (test_aarch64_sve2_svsubwt_u16, "test_aarch64_sve2_svsubwt_u16"),
            (test_aarch64_sve2_svsubwt_n_u16, "test_aarch64_sve2_svsubwt_n_u16"),
            (test_aarch64_sve2_svsubwt_u32, "test_aarch64_sve2_svsubwt_u32"),
            (test_aarch64_sve2_svsubwt_n_u32, "test_aarch64_sve2_svsubwt_n_u32"),
            (test_aarch64_sve2_svsubwt_u64, "test_aarch64_sve2_svsubwt_u64"),
            (test_aarch64_sve2_svsubwt_n_u64, "test_aarch64_sve2_svsubwt_n_u64"),
            (test_aarch64_sve2_svtbx_f32, "test_aarch64_sve2_svtbx_f32"),
            (test_aarch64_sve2_svtbx_f64, "test_aarch64_sve2_svtbx_f64"),
            (test_aarch64_sve2_svtbx_s8, "test_aarch64_sve2_svtbx_s8"),
            (test_aarch64_sve2_svtbx_s16, "test_aarch64_sve2_svtbx_s16"),
            (test_aarch64_sve2_svtbx_s32, "test_aarch64_sve2_svtbx_s32"),
            (test_aarch64_sve2_svtbx_s64, "test_aarch64_sve2_svtbx_s64"),
            (test_aarch64_sve2_svtbx_u8, "test_aarch64_sve2_svtbx_u8"),
            (test_aarch64_sve2_svtbx_u16, "test_aarch64_sve2_svtbx_u16"),
            (test_aarch64_sve2_svtbx_u32, "test_aarch64_sve2_svtbx_u32"),
            (test_aarch64_sve2_svtbx_u64, "test_aarch64_sve2_svtbx_u64"),
            (test_aarch64_sve2_svunpkhi_b, "test_aarch64_sve2_svunpkhi_b"),
            (test_aarch64_sve2_svunpkhi_s16, "test_aarch64_sve2_svunpkhi_s16"),
            (test_aarch64_sve2_svunpkhi_s32, "test_aarch64_sve2_svunpkhi_s32"),
            (test_aarch64_sve2_svunpkhi_s64, "test_aarch64_sve2_svunpkhi_s64"),
            (test_aarch64_sve2_svunpkhi_u16, "test_aarch64_sve2_svunpkhi_u16"),
            (test_aarch64_sve2_svunpkhi_u32, "test_aarch64_sve2_svunpkhi_u32"),
            (test_aarch64_sve2_svunpkhi_u64, "test_aarch64_sve2_svunpkhi_u64"),
            (test_aarch64_sve2_svunpklo_b, "test_aarch64_sve2_svunpklo_b"),
            (test_aarch64_sve2_svunpklo_s16, "test_aarch64_sve2_svunpklo_s16"),
            (test_aarch64_sve2_svunpklo_s32, "test_aarch64_sve2_svunpklo_s32"),
            (test_aarch64_sve2_svunpklo_s64, "test_aarch64_sve2_svunpklo_s64"),
            (test_aarch64_sve2_svunpklo_u16, "test_aarch64_sve2_svunpklo_u16"),
            (test_aarch64_sve2_svunpklo_u32, "test_aarch64_sve2_svunpklo_u32"),
            (test_aarch64_sve2_svunpklo_u64, "test_aarch64_sve2_svunpklo_u64"),
            (test_aarch64_sve2_svuqadd_s8_m, "test_aarch64_sve2_svuqadd_s8_m"),
            (test_aarch64_sve2_svuqadd_n_s8_m, "test_aarch64_sve2_svuqadd_n_s8_m"),
            (test_aarch64_sve2_svuqadd_s8_x, "test_aarch64_sve2_svuqadd_s8_x"),
            (test_aarch64_sve2_svuqadd_n_s8_x, "test_aarch64_sve2_svuqadd_n_s8_x"),
            (test_aarch64_sve2_svuqadd_s8_z, "test_aarch64_sve2_svuqadd_s8_z"),
            (test_aarch64_sve2_svuqadd_n_s8_z, "test_aarch64_sve2_svuqadd_n_s8_z"),
            (test_aarch64_sve2_svuqadd_s16_m, "test_aarch64_sve2_svuqadd_s16_m"),
            (test_aarch64_sve2_svuqadd_n_s16_m, "test_aarch64_sve2_svuqadd_n_s16_m"),
            (test_aarch64_sve2_svuqadd_s16_x, "test_aarch64_sve2_svuqadd_s16_x"),
            (test_aarch64_sve2_svuqadd_n_s16_x, "test_aarch64_sve2_svuqadd_n_s16_x"),
            (test_aarch64_sve2_svuqadd_s16_z, "test_aarch64_sve2_svuqadd_s16_z"),
            (test_aarch64_sve2_svuqadd_n_s16_z, "test_aarch64_sve2_svuqadd_n_s16_z"),
            (test_aarch64_sve2_svuqadd_s32_m, "test_aarch64_sve2_svuqadd_s32_m"),
            (test_aarch64_sve2_svuqadd_n_s32_m, "test_aarch64_sve2_svuqadd_n_s32_m"),
            (test_aarch64_sve2_svuqadd_s32_x, "test_aarch64_sve2_svuqadd_s32_x"),
            (test_aarch64_sve2_svuqadd_n_s32_x, "test_aarch64_sve2_svuqadd_n_s32_x"),
            (test_aarch64_sve2_svuqadd_s32_z, "test_aarch64_sve2_svuqadd_s32_z"),
            (test_aarch64_sve2_svuqadd_n_s32_z, "test_aarch64_sve2_svuqadd_n_s32_z"),
            (test_aarch64_sve2_svuqadd_s64_m, "test_aarch64_sve2_svuqadd_s64_m"),
            (test_aarch64_sve2_svuqadd_n_s64_m, "test_aarch64_sve2_svuqadd_n_s64_m"),
            (test_aarch64_sve2_svuqadd_s64_x, "test_aarch64_sve2_svuqadd_s64_x"),
            (test_aarch64_sve2_svuqadd_n_s64_x, "test_aarch64_sve2_svuqadd_n_s64_x"),
            (test_aarch64_sve2_svuqadd_s64_z, "test_aarch64_sve2_svuqadd_s64_z"),
            (test_aarch64_sve2_svuqadd_n_s64_z, "test_aarch64_sve2_svuqadd_n_s64_z"),
            (test_aarch64_sve2_svwhilege_b8_s32, "test_aarch64_sve2_svwhilege_b8_s32"),
            (
                test_aarch64_sve2_svwhilege_b16_s32,
                "test_aarch64_sve2_svwhilege_b16_s32",
            ),
            (
                test_aarch64_sve2_svwhilege_b32_s32,
                "test_aarch64_sve2_svwhilege_b32_s32",
            ),
            (
                test_aarch64_sve2_svwhilege_b64_s32,
                "test_aarch64_sve2_svwhilege_b64_s32",
            ),
            (test_aarch64_sve2_svwhilege_b8_s64, "test_aarch64_sve2_svwhilege_b8_s64"),
            (
                test_aarch64_sve2_svwhilege_b16_s64,
                "test_aarch64_sve2_svwhilege_b16_s64",
            ),
            (
                test_aarch64_sve2_svwhilege_b32_s64,
                "test_aarch64_sve2_svwhilege_b32_s64",
            ),
            (
                test_aarch64_sve2_svwhilege_b64_s64,
                "test_aarch64_sve2_svwhilege_b64_s64",
            ),
            (test_aarch64_sve2_svwhilege_b8_u32, "test_aarch64_sve2_svwhilege_b8_u32"),
            (
                test_aarch64_sve2_svwhilege_b16_u32,
                "test_aarch64_sve2_svwhilege_b16_u32",
            ),
            (
                test_aarch64_sve2_svwhilege_b32_u32,
                "test_aarch64_sve2_svwhilege_b32_u32",
            ),
            (
                test_aarch64_sve2_svwhilege_b64_u32,
                "test_aarch64_sve2_svwhilege_b64_u32",
            ),
            (test_aarch64_sve2_svwhilege_b8_u64, "test_aarch64_sve2_svwhilege_b8_u64"),
            (
                test_aarch64_sve2_svwhilege_b16_u64,
                "test_aarch64_sve2_svwhilege_b16_u64",
            ),
            (
                test_aarch64_sve2_svwhilege_b32_u64,
                "test_aarch64_sve2_svwhilege_b32_u64",
            ),
            (
                test_aarch64_sve2_svwhilege_b64_u64,
                "test_aarch64_sve2_svwhilege_b64_u64",
            ),
            (test_aarch64_sve2_svwhilegt_b8_s32, "test_aarch64_sve2_svwhilegt_b8_s32"),
            (
                test_aarch64_sve2_svwhilegt_b16_s32,
                "test_aarch64_sve2_svwhilegt_b16_s32",
            ),
            (
                test_aarch64_sve2_svwhilegt_b32_s32,
                "test_aarch64_sve2_svwhilegt_b32_s32",
            ),
            (
                test_aarch64_sve2_svwhilegt_b64_s32,
                "test_aarch64_sve2_svwhilegt_b64_s32",
            ),
            (test_aarch64_sve2_svwhilegt_b8_s64, "test_aarch64_sve2_svwhilegt_b8_s64"),
            (
                test_aarch64_sve2_svwhilegt_b16_s64,
                "test_aarch64_sve2_svwhilegt_b16_s64",
            ),
            (
                test_aarch64_sve2_svwhilegt_b32_s64,
                "test_aarch64_sve2_svwhilegt_b32_s64",
            ),
            (
                test_aarch64_sve2_svwhilegt_b64_s64,
                "test_aarch64_sve2_svwhilegt_b64_s64",
            ),
            (test_aarch64_sve2_svwhilegt_b8_u32, "test_aarch64_sve2_svwhilegt_b8_u32"),
            (
                test_aarch64_sve2_svwhilegt_b16_u32,
                "test_aarch64_sve2_svwhilegt_b16_u32",
            ),
            (
                test_aarch64_sve2_svwhilegt_b32_u32,
                "test_aarch64_sve2_svwhilegt_b32_u32",
            ),
            (
                test_aarch64_sve2_svwhilegt_b64_u32,
                "test_aarch64_sve2_svwhilegt_b64_u32",
            ),
            (test_aarch64_sve2_svwhilegt_b8_u64, "test_aarch64_sve2_svwhilegt_b8_u64"),
            (
                test_aarch64_sve2_svwhilegt_b16_u64,
                "test_aarch64_sve2_svwhilegt_b16_u64",
            ),
            (
                test_aarch64_sve2_svwhilegt_b32_u64,
                "test_aarch64_sve2_svwhilegt_b32_u64",
            ),
            (
                test_aarch64_sve2_svwhilegt_b64_u64,
                "test_aarch64_sve2_svwhilegt_b64_u64",
            ),
            (test_aarch64_sve2_svxar_n_s8, "test_aarch64_sve2_svxar_n_s8"),
            (test_aarch64_sve2_svxar_n_s8_imm_2, "test_aarch64_sve2_svxar_n_s8_imm_2"),
            (test_aarch64_sve2_svxar_n_s8_imm_8, "test_aarch64_sve2_svxar_n_s8_imm_8"),
            (test_aarch64_sve2_svxar_n_s8_imm_4, "test_aarch64_sve2_svxar_n_s8_imm_4"),
            (test_aarch64_sve2_svxar_n_s16, "test_aarch64_sve2_svxar_n_s16"),
            (
                test_aarch64_sve2_svxar_n_s16_imm_2,
                "test_aarch64_sve2_svxar_n_s16_imm_2",
            ),
            (
                test_aarch64_sve2_svxar_n_s16_imm_16,
                "test_aarch64_sve2_svxar_n_s16_imm_16",
            ),
            (
                test_aarch64_sve2_svxar_n_s16_imm_8,
                "test_aarch64_sve2_svxar_n_s16_imm_8",
            ),
            (test_aarch64_sve2_svxar_n_s32, "test_aarch64_sve2_svxar_n_s32"),
            (
                test_aarch64_sve2_svxar_n_s32_imm_2,
                "test_aarch64_sve2_svxar_n_s32_imm_2",
            ),
            (
                test_aarch64_sve2_svxar_n_s32_imm_32,
                "test_aarch64_sve2_svxar_n_s32_imm_32",
            ),
            (
                test_aarch64_sve2_svxar_n_s32_imm_31,
                "test_aarch64_sve2_svxar_n_s32_imm_31",
            ),
            (
                test_aarch64_sve2_svxar_n_s32_imm_16,
                "test_aarch64_sve2_svxar_n_s32_imm_16",
            ),
            (test_aarch64_sve2_svxar_n_s64, "test_aarch64_sve2_svxar_n_s64"),
            (
                test_aarch64_sve2_svxar_n_s64_imm_2,
                "test_aarch64_sve2_svxar_n_s64_imm_2",
            ),
            (
                test_aarch64_sve2_svxar_n_s64_imm_64,
                "test_aarch64_sve2_svxar_n_s64_imm_64",
            ),
            (
                test_aarch64_sve2_svxar_n_s64_imm_31,
                "test_aarch64_sve2_svxar_n_s64_imm_31",
            ),
            (
                test_aarch64_sve2_svxar_n_s64_imm_32,
                "test_aarch64_sve2_svxar_n_s64_imm_32",
            ),
            (test_aarch64_sve2_svxar_n_u8, "test_aarch64_sve2_svxar_n_u8"),
            (test_aarch64_sve2_svxar_n_u8_imm_2, "test_aarch64_sve2_svxar_n_u8_imm_2"),
            (test_aarch64_sve2_svxar_n_u8_imm_8, "test_aarch64_sve2_svxar_n_u8_imm_8"),
            (test_aarch64_sve2_svxar_n_u8_imm_4, "test_aarch64_sve2_svxar_n_u8_imm_4"),
            (test_aarch64_sve2_svxar_n_u16, "test_aarch64_sve2_svxar_n_u16"),
            (
                test_aarch64_sve2_svxar_n_u16_imm_2,
                "test_aarch64_sve2_svxar_n_u16_imm_2",
            ),
            (
                test_aarch64_sve2_svxar_n_u16_imm_16,
                "test_aarch64_sve2_svxar_n_u16_imm_16",
            ),
            (
                test_aarch64_sve2_svxar_n_u16_imm_8,
                "test_aarch64_sve2_svxar_n_u16_imm_8",
            ),
            (test_aarch64_sve2_svxar_n_u32, "test_aarch64_sve2_svxar_n_u32"),
            (
                test_aarch64_sve2_svxar_n_u32_imm_2,
                "test_aarch64_sve2_svxar_n_u32_imm_2",
            ),
            (
                test_aarch64_sve2_svxar_n_u32_imm_32,
                "test_aarch64_sve2_svxar_n_u32_imm_32",
            ),
            (
                test_aarch64_sve2_svxar_n_u32_imm_31,
                "test_aarch64_sve2_svxar_n_u32_imm_31",
            ),
            (
                test_aarch64_sve2_svxar_n_u32_imm_16,
                "test_aarch64_sve2_svxar_n_u32_imm_16",
            ),
            (test_aarch64_sve2_svxar_n_u64, "test_aarch64_sve2_svxar_n_u64"),
            (
                test_aarch64_sve2_svxar_n_u64_imm_2,
                "test_aarch64_sve2_svxar_n_u64_imm_2",
            ),
            (
                test_aarch64_sve2_svxar_n_u64_imm_64,
                "test_aarch64_sve2_svxar_n_u64_imm_64",
            ),
            (
                test_aarch64_sve2_svxar_n_u64_imm_31,
                "test_aarch64_sve2_svxar_n_u64_imm_31",
            ),
            (
                test_aarch64_sve2_svxar_n_u64_imm_32,
                "test_aarch64_sve2_svxar_n_u64_imm_32",
            ),
        ]
    }
}
