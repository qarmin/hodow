mod cast;
mod concat;
mod extract;
mod insert;
mod vext2xv;
mod xbnz;
mod xbz;
mod xvadd;
mod xvaddwev;
mod xvaddwod;
mod xvandi;
mod xvbitclri;
mod xvbitrevi;
mod xvbitsel;
mod xvbitseli;
mod xvbitseti;
mod xvdiv;
mod xvexth;
mod xvextl;
mod xvextrins;
mod xvfclass;
mod xvfcmp;
mod xvfcvt;
mod xvfcvth;
mod xvfcvtl;
mod xvffint;
mod xvffinth;
mod xvffintl;
mod xvflogb;
mod xvfmax;
mod xvfmaxa;
mod xvfmin;
mod xvfmina;
mod xvfrecipe;
mod xvfrint;
mod xvfrintrne;
mod xvfrsqrte;
mod xvfrstp;
mod xvfrstpi;
mod xvftint;
mod xvftinth;
mod xvftintl;
mod xvftintrm;
mod xvftintrmh;
mod xvftintrml;
mod xvftintrne;
mod xvftintrneh;
mod xvftintrnel;
mod xvftintrp;
mod xvftintrph;
mod xvftintrpl;
mod xvftintrz;
mod xvftintrzh;
mod xvftintrzl;
mod xvhaddw;
mod xvhsubw;
mod xvinsve0;
mod xvldrepl;
mod xvmaddwev;
mod xvmaddwod;
mod xvmod;
mod xvmskgez;
mod xvmskltz;
mod xvmsknz;
mod xvmulwev;
mod xvmulwod;
mod xvnori;
mod xvori;
mod xvperm;
mod xvpermi;
mod xvpickve;
mod xvreplve;
mod xvsat;
mod xvshuf;
mod xvshuf4i;
mod xvsigncov;
mod xvsllwil;
mod xvsran;
mod xvsrani;
mod xvsrar;
mod xvsrari;
mod xvsrarn;
mod xvsrarni;
mod xvsrln;
mod xvsrlni;
mod xvsrlr;
mod xvsrlri;
mod xvsrlrn;
mod xvsrlrni;
mod xvssran;
mod xvssrani;
mod xvssrarn;
mod xvssrarni;
mod xvssrln;
mod xvssrlni;
mod xvssrlrn;
mod xvssrlrni;
mod xvstelm;
mod xvsub;
mod xvsubi;
mod xvsubwev;
mod xvsubwod;
mod xvxori;

use crate::cpu::auto_generated::loongarch64::lasx::cast::*;
use crate::cpu::auto_generated::loongarch64::lasx::concat::*;
use crate::cpu::auto_generated::loongarch64::lasx::extract::*;
use crate::cpu::auto_generated::loongarch64::lasx::insert::*;
use crate::cpu::auto_generated::loongarch64::lasx::vext2xv::*;
use crate::cpu::auto_generated::loongarch64::lasx::xbnz::*;
use crate::cpu::auto_generated::loongarch64::lasx::xbz::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvadd::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvaddwev::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvaddwod::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvandi::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvbitclri::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvbitrevi::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvbitsel::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvbitseli::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvbitseti::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvdiv::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvexth::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvextl::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvextrins::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvfclass::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvfcmp::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvfcvt::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvfcvth::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvfcvtl::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvffint::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvffinth::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvffintl::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvflogb::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvfmax::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvfmaxa::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvfmin::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvfmina::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvfrecipe::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvfrint::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvfrintrne::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvfrsqrte::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvfrstp::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvfrstpi::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvftint::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvftinth::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvftintl::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvftintrm::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvftintrmh::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvftintrml::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvftintrne::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvftintrneh::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvftintrnel::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvftintrp::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvftintrph::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvftintrpl::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvftintrz::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvftintrzh::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvftintrzl::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvhaddw::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvhsubw::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvinsve0::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvldrepl::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvmaddwev::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvmaddwod::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvmod::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvmskgez::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvmskltz::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvmsknz::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvmulwev::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvmulwod::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvnori::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvori::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvperm::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvpermi::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvpickve::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvreplve::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsat::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvshuf::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvshuf4i::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsigncov::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsllwil::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsran::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsrani::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsrar::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsrari::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsrarn::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsrarni::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsrln::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsrlni::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsrlr::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsrlri::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsrlrn::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsrlrni::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvssran::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvssrani::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvssrarn::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvssrarni::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvssrln::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvssrlni::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvssrlrn::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvssrlrni::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvstelm::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsub::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsubi::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsubwev::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvsubwod::*;
use crate::cpu::auto_generated::loongarch64::lasx::xvxori::*;

use crate::cpu::{ExtensionTest, TestFunction};

#[allow(non_camel_case_types)]
pub struct LASX;

impl ExtensionTest for LASX {
    fn get_name() -> &'static str {
        "loongarch64::LASX"
    }

    fn get_tests() -> &'static [(TestFunction, &'static str)] {
        &[
            (
                test_loongarch64_lasx_lasx_xvsrar_b,
                "test_loongarch64_lasx_lasx_xvsrar_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrar_h,
                "test_loongarch64_lasx_lasx_xvsrar_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrar_w,
                "test_loongarch64_lasx_lasx_xvsrar_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrar_d,
                "test_loongarch64_lasx_lasx_xvsrar_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrari_b,
                "test_loongarch64_lasx_lasx_xvsrari_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrari_h,
                "test_loongarch64_lasx_lasx_xvsrari_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrari_w,
                "test_loongarch64_lasx_lasx_xvsrari_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrari_d,
                "test_loongarch64_lasx_lasx_xvsrari_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlr_b,
                "test_loongarch64_lasx_lasx_xvsrlr_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlr_h,
                "test_loongarch64_lasx_lasx_xvsrlr_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlr_w,
                "test_loongarch64_lasx_lasx_xvsrlr_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlr_d,
                "test_loongarch64_lasx_lasx_xvsrlr_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlri_b,
                "test_loongarch64_lasx_lasx_xvsrlri_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlri_h,
                "test_loongarch64_lasx_lasx_xvsrlri_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlri_w,
                "test_loongarch64_lasx_lasx_xvsrlri_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlri_d,
                "test_loongarch64_lasx_lasx_xvsrlri_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvbitclri_b,
                "test_loongarch64_lasx_lasx_xvbitclri_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvbitclri_h,
                "test_loongarch64_lasx_lasx_xvbitclri_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvbitclri_w,
                "test_loongarch64_lasx_lasx_xvbitclri_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvbitclri_d,
                "test_loongarch64_lasx_lasx_xvbitclri_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvbitseti_b,
                "test_loongarch64_lasx_lasx_xvbitseti_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvbitseti_h,
                "test_loongarch64_lasx_lasx_xvbitseti_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvbitseti_w,
                "test_loongarch64_lasx_lasx_xvbitseti_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvbitseti_d,
                "test_loongarch64_lasx_lasx_xvbitseti_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvbitrevi_b,
                "test_loongarch64_lasx_lasx_xvbitrevi_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvbitrevi_h,
                "test_loongarch64_lasx_lasx_xvbitrevi_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvbitrevi_w,
                "test_loongarch64_lasx_lasx_xvbitrevi_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvbitrevi_d,
                "test_loongarch64_lasx_lasx_xvbitrevi_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubi_bu,
                "test_loongarch64_lasx_lasx_xvsubi_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubi_hu,
                "test_loongarch64_lasx_lasx_xvsubi_hu",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubi_wu,
                "test_loongarch64_lasx_lasx_xvsubi_wu",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubi_du,
                "test_loongarch64_lasx_lasx_xvsubi_du",
            ),
            (test_loongarch64_lasx_lasx_xvsat_b, "test_loongarch64_lasx_lasx_xvsat_b"),
            (test_loongarch64_lasx_lasx_xvsat_h, "test_loongarch64_lasx_lasx_xvsat_h"),
            (test_loongarch64_lasx_lasx_xvsat_w, "test_loongarch64_lasx_lasx_xvsat_w"),
            (test_loongarch64_lasx_lasx_xvsat_d, "test_loongarch64_lasx_lasx_xvsat_d"),
            (
                test_loongarch64_lasx_lasx_xvsat_bu,
                "test_loongarch64_lasx_lasx_xvsat_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvsat_hu,
                "test_loongarch64_lasx_lasx_xvsat_hu",
            ),
            (
                test_loongarch64_lasx_lasx_xvsat_wu,
                "test_loongarch64_lasx_lasx_xvsat_wu",
            ),
            (
                test_loongarch64_lasx_lasx_xvsat_du,
                "test_loongarch64_lasx_lasx_xvsat_du",
            ),
            (test_loongarch64_lasx_lasx_xvdiv_b, "test_loongarch64_lasx_lasx_xvdiv_b"),
            (test_loongarch64_lasx_lasx_xvdiv_h, "test_loongarch64_lasx_lasx_xvdiv_h"),
            (test_loongarch64_lasx_lasx_xvdiv_w, "test_loongarch64_lasx_lasx_xvdiv_w"),
            (test_loongarch64_lasx_lasx_xvdiv_d, "test_loongarch64_lasx_lasx_xvdiv_d"),
            (
                test_loongarch64_lasx_lasx_xvdiv_bu,
                "test_loongarch64_lasx_lasx_xvdiv_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvdiv_hu,
                "test_loongarch64_lasx_lasx_xvdiv_hu",
            ),
            (
                test_loongarch64_lasx_lasx_xvdiv_wu,
                "test_loongarch64_lasx_lasx_xvdiv_wu",
            ),
            (
                test_loongarch64_lasx_lasx_xvdiv_du,
                "test_loongarch64_lasx_lasx_xvdiv_du",
            ),
            (
                test_loongarch64_lasx_lasx_xvhaddw_h_b,
                "test_loongarch64_lasx_lasx_xvhaddw_h_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvhaddw_w_h,
                "test_loongarch64_lasx_lasx_xvhaddw_w_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvhaddw_d_w,
                "test_loongarch64_lasx_lasx_xvhaddw_d_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvhaddw_hu_bu,
                "test_loongarch64_lasx_lasx_xvhaddw_hu_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvhaddw_wu_hu,
                "test_loongarch64_lasx_lasx_xvhaddw_wu_hu",
            ),
            (
                test_loongarch64_lasx_lasx_xvhaddw_du_wu,
                "test_loongarch64_lasx_lasx_xvhaddw_du_wu",
            ),
            (
                test_loongarch64_lasx_lasx_xvhsubw_h_b,
                "test_loongarch64_lasx_lasx_xvhsubw_h_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvhsubw_w_h,
                "test_loongarch64_lasx_lasx_xvhsubw_w_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvhsubw_d_w,
                "test_loongarch64_lasx_lasx_xvhsubw_d_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvhsubw_hu_bu,
                "test_loongarch64_lasx_lasx_xvhsubw_hu_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvhsubw_wu_hu,
                "test_loongarch64_lasx_lasx_xvhsubw_wu_hu",
            ),
            (
                test_loongarch64_lasx_lasx_xvhsubw_du_wu,
                "test_loongarch64_lasx_lasx_xvhsubw_du_wu",
            ),
            (test_loongarch64_lasx_lasx_xvmod_b, "test_loongarch64_lasx_lasx_xvmod_b"),
            (test_loongarch64_lasx_lasx_xvmod_h, "test_loongarch64_lasx_lasx_xvmod_h"),
            (test_loongarch64_lasx_lasx_xvmod_w, "test_loongarch64_lasx_lasx_xvmod_w"),
            (test_loongarch64_lasx_lasx_xvmod_d, "test_loongarch64_lasx_lasx_xvmod_d"),
            (
                test_loongarch64_lasx_lasx_xvmod_bu,
                "test_loongarch64_lasx_lasx_xvmod_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvmod_hu,
                "test_loongarch64_lasx_lasx_xvmod_hu",
            ),
            (
                test_loongarch64_lasx_lasx_xvmod_wu,
                "test_loongarch64_lasx_lasx_xvmod_wu",
            ),
            (
                test_loongarch64_lasx_lasx_xvmod_du,
                "test_loongarch64_lasx_lasx_xvmod_du",
            ),
            (
                test_loongarch64_lasx_lasx_xvshuf_b,
                "test_loongarch64_lasx_lasx_xvshuf_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvshuf_h,
                "test_loongarch64_lasx_lasx_xvshuf_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvshuf_w,
                "test_loongarch64_lasx_lasx_xvshuf_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvshuf_d,
                "test_loongarch64_lasx_lasx_xvshuf_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvandi_b,
                "test_loongarch64_lasx_lasx_xvandi_b",
            ),
            (test_loongarch64_lasx_lasx_xvori_b, "test_loongarch64_lasx_lasx_xvori_b"),
            (
                test_loongarch64_lasx_lasx_xvnori_b,
                "test_loongarch64_lasx_lasx_xvnori_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvxori_b,
                "test_loongarch64_lasx_lasx_xvxori_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvbitsel_v,
                "test_loongarch64_lasx_lasx_xvbitsel_v",
            ),
            (
                test_loongarch64_lasx_lasx_xvbitseli_b,
                "test_loongarch64_lasx_lasx_xvbitseli_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcvt_h_s,
                "test_loongarch64_lasx_lasx_xvfcvt_h_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcvt_s_d,
                "test_loongarch64_lasx_lasx_xvfcvt_s_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfmin_s,
                "test_loongarch64_lasx_lasx_xvfmin_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfmin_d,
                "test_loongarch64_lasx_lasx_xvfmin_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfmina_s,
                "test_loongarch64_lasx_lasx_xvfmina_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfmina_d,
                "test_loongarch64_lasx_lasx_xvfmina_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfmax_s,
                "test_loongarch64_lasx_lasx_xvfmax_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfmax_d,
                "test_loongarch64_lasx_lasx_xvfmax_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfmaxa_s,
                "test_loongarch64_lasx_lasx_xvfmaxa_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfmaxa_d,
                "test_loongarch64_lasx_lasx_xvfmaxa_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfclass_s,
                "test_loongarch64_lasx_lasx_xvfclass_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfclass_d,
                "test_loongarch64_lasx_lasx_xvfclass_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfrecipe_s,
                "test_loongarch64_lasx_lasx_xvfrecipe_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfrecipe_d,
                "test_loongarch64_lasx_lasx_xvfrecipe_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfrsqrte_s,
                "test_loongarch64_lasx_lasx_xvfrsqrte_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfrsqrte_d,
                "test_loongarch64_lasx_lasx_xvfrsqrte_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfrint_s,
                "test_loongarch64_lasx_lasx_xvfrint_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfrint_d,
                "test_loongarch64_lasx_lasx_xvfrint_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvflogb_s,
                "test_loongarch64_lasx_lasx_xvflogb_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvflogb_d,
                "test_loongarch64_lasx_lasx_xvflogb_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcvth_s_h,
                "test_loongarch64_lasx_lasx_xvfcvth_s_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcvth_d_s,
                "test_loongarch64_lasx_lasx_xvfcvth_d_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcvtl_s_h,
                "test_loongarch64_lasx_lasx_xvfcvtl_s_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcvtl_d_s,
                "test_loongarch64_lasx_lasx_xvfcvtl_d_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvftint_w_s,
                "test_loongarch64_lasx_lasx_xvftint_w_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvftint_l_d,
                "test_loongarch64_lasx_lasx_xvftint_l_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvftint_wu_s,
                "test_loongarch64_lasx_lasx_xvftint_wu_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvftint_lu_d,
                "test_loongarch64_lasx_lasx_xvftint_lu_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrz_w_s,
                "test_loongarch64_lasx_lasx_xvftintrz_w_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrz_l_d,
                "test_loongarch64_lasx_lasx_xvftintrz_l_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrz_wu_s,
                "test_loongarch64_lasx_lasx_xvftintrz_wu_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrz_lu_d,
                "test_loongarch64_lasx_lasx_xvftintrz_lu_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvffint_s_w,
                "test_loongarch64_lasx_lasx_xvffint_s_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvffint_d_l,
                "test_loongarch64_lasx_lasx_xvffint_d_l",
            ),
            (
                test_loongarch64_lasx_lasx_xvffint_s_wu,
                "test_loongarch64_lasx_lasx_xvffint_s_wu",
            ),
            (
                test_loongarch64_lasx_lasx_xvffint_d_lu,
                "test_loongarch64_lasx_lasx_xvffint_d_lu",
            ),
            (
                test_loongarch64_lasx_lasx_xvreplve_b,
                "test_loongarch64_lasx_lasx_xvreplve_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvreplve_h,
                "test_loongarch64_lasx_lasx_xvreplve_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvreplve_w,
                "test_loongarch64_lasx_lasx_xvreplve_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvreplve_d,
                "test_loongarch64_lasx_lasx_xvreplve_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvpermi_w,
                "test_loongarch64_lasx_lasx_xvpermi_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsllwil_h_b,
                "test_loongarch64_lasx_lasx_xvsllwil_h_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvsllwil_w_h,
                "test_loongarch64_lasx_lasx_xvsllwil_w_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvsllwil_d_w,
                "test_loongarch64_lasx_lasx_xvsllwil_d_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsllwil_hu_bu,
                "test_loongarch64_lasx_lasx_xvsllwil_hu_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvsllwil_wu_hu,
                "test_loongarch64_lasx_lasx_xvsllwil_wu_hu",
            ),
            (
                test_loongarch64_lasx_lasx_xvsllwil_du_wu,
                "test_loongarch64_lasx_lasx_xvsllwil_du_wu",
            ),
            (
                test_loongarch64_lasx_lasx_xvsran_b_h,
                "test_loongarch64_lasx_lasx_xvsran_b_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvsran_h_w,
                "test_loongarch64_lasx_lasx_xvsran_h_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsran_w_d,
                "test_loongarch64_lasx_lasx_xvsran_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvssran_b_h,
                "test_loongarch64_lasx_lasx_xvssran_b_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvssran_h_w,
                "test_loongarch64_lasx_lasx_xvssran_h_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvssran_w_d,
                "test_loongarch64_lasx_lasx_xvssran_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvssran_bu_h,
                "test_loongarch64_lasx_lasx_xvssran_bu_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvssran_hu_w,
                "test_loongarch64_lasx_lasx_xvssran_hu_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvssran_wu_d,
                "test_loongarch64_lasx_lasx_xvssran_wu_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrarn_b_h,
                "test_loongarch64_lasx_lasx_xvsrarn_b_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrarn_h_w,
                "test_loongarch64_lasx_lasx_xvsrarn_h_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrarn_w_d,
                "test_loongarch64_lasx_lasx_xvsrarn_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrarn_b_h,
                "test_loongarch64_lasx_lasx_xvssrarn_b_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrarn_h_w,
                "test_loongarch64_lasx_lasx_xvssrarn_h_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrarn_w_d,
                "test_loongarch64_lasx_lasx_xvssrarn_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrarn_bu_h,
                "test_loongarch64_lasx_lasx_xvssrarn_bu_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrarn_hu_w,
                "test_loongarch64_lasx_lasx_xvssrarn_hu_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrarn_wu_d,
                "test_loongarch64_lasx_lasx_xvssrarn_wu_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrln_b_h,
                "test_loongarch64_lasx_lasx_xvsrln_b_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrln_h_w,
                "test_loongarch64_lasx_lasx_xvsrln_h_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrln_w_d,
                "test_loongarch64_lasx_lasx_xvsrln_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrln_bu_h,
                "test_loongarch64_lasx_lasx_xvssrln_bu_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrln_hu_w,
                "test_loongarch64_lasx_lasx_xvssrln_hu_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrln_wu_d,
                "test_loongarch64_lasx_lasx_xvssrln_wu_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlrn_b_h,
                "test_loongarch64_lasx_lasx_xvsrlrn_b_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlrn_h_w,
                "test_loongarch64_lasx_lasx_xvsrlrn_h_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlrn_w_d,
                "test_loongarch64_lasx_lasx_xvsrlrn_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlrn_bu_h,
                "test_loongarch64_lasx_lasx_xvssrlrn_bu_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlrn_hu_w,
                "test_loongarch64_lasx_lasx_xvssrlrn_hu_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlrn_wu_d,
                "test_loongarch64_lasx_lasx_xvssrlrn_wu_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfrstpi_b,
                "test_loongarch64_lasx_lasx_xvfrstpi_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvfrstpi_h,
                "test_loongarch64_lasx_lasx_xvfrstpi_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvfrstp_b,
                "test_loongarch64_lasx_lasx_xvfrstp_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvfrstp_h,
                "test_loongarch64_lasx_lasx_xvfrstp_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvshuf4i_d,
                "test_loongarch64_lasx_lasx_xvshuf4i_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvextrins_b,
                "test_loongarch64_lasx_lasx_xvextrins_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvextrins_h,
                "test_loongarch64_lasx_lasx_xvextrins_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvextrins_w,
                "test_loongarch64_lasx_lasx_xvextrins_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvextrins_d,
                "test_loongarch64_lasx_lasx_xvextrins_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvmskltz_b,
                "test_loongarch64_lasx_lasx_xvmskltz_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvmskltz_h,
                "test_loongarch64_lasx_lasx_xvmskltz_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvmskltz_w,
                "test_loongarch64_lasx_lasx_xvmskltz_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvmskltz_d,
                "test_loongarch64_lasx_lasx_xvmskltz_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvsigncov_b,
                "test_loongarch64_lasx_lasx_xvsigncov_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvsigncov_h,
                "test_loongarch64_lasx_lasx_xvsigncov_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvsigncov_w,
                "test_loongarch64_lasx_lasx_xvsigncov_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsigncov_d,
                "test_loongarch64_lasx_lasx_xvsigncov_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrne_w_s,
                "test_loongarch64_lasx_lasx_xvftintrne_w_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrne_l_d,
                "test_loongarch64_lasx_lasx_xvftintrne_l_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrp_w_s,
                "test_loongarch64_lasx_lasx_xvftintrp_w_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrp_l_d,
                "test_loongarch64_lasx_lasx_xvftintrp_l_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrm_w_s,
                "test_loongarch64_lasx_lasx_xvftintrm_w_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrm_l_d,
                "test_loongarch64_lasx_lasx_xvftintrm_l_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvftint_w_d,
                "test_loongarch64_lasx_lasx_xvftint_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvffint_s_l,
                "test_loongarch64_lasx_lasx_xvffint_s_l",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrz_w_d,
                "test_loongarch64_lasx_lasx_xvftintrz_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrp_w_d,
                "test_loongarch64_lasx_lasx_xvftintrp_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrm_w_d,
                "test_loongarch64_lasx_lasx_xvftintrm_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrne_w_d,
                "test_loongarch64_lasx_lasx_xvftintrne_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvftinth_l_s,
                "test_loongarch64_lasx_lasx_xvftinth_l_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintl_l_s,
                "test_loongarch64_lasx_lasx_xvftintl_l_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvffinth_d_w,
                "test_loongarch64_lasx_lasx_xvffinth_d_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvffintl_d_w,
                "test_loongarch64_lasx_lasx_xvffintl_d_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrzh_l_s,
                "test_loongarch64_lasx_lasx_xvftintrzh_l_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrzl_l_s,
                "test_loongarch64_lasx_lasx_xvftintrzl_l_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrph_l_s,
                "test_loongarch64_lasx_lasx_xvftintrph_l_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrpl_l_s,
                "test_loongarch64_lasx_lasx_xvftintrpl_l_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrmh_l_s,
                "test_loongarch64_lasx_lasx_xvftintrmh_l_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrml_l_s,
                "test_loongarch64_lasx_lasx_xvftintrml_l_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrneh_l_s,
                "test_loongarch64_lasx_lasx_xvftintrneh_l_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvftintrnel_l_s,
                "test_loongarch64_lasx_lasx_xvftintrnel_l_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfrintrne_s,
                "test_loongarch64_lasx_lasx_xvfrintrne_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfrintrne_d,
                "test_loongarch64_lasx_lasx_xvfrintrne_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvstelm_b,
                "test_loongarch64_lasx_lasx_xvstelm_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvstelm_h,
                "test_loongarch64_lasx_lasx_xvstelm_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvstelm_w,
                "test_loongarch64_lasx_lasx_xvstelm_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvstelm_d,
                "test_loongarch64_lasx_lasx_xvstelm_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvinsve0_w,
                "test_loongarch64_lasx_lasx_xvinsve0_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvinsve0_d,
                "test_loongarch64_lasx_lasx_xvinsve0_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvpickve_w,
                "test_loongarch64_lasx_lasx_xvpickve_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvpickve_d,
                "test_loongarch64_lasx_lasx_xvpickve_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlrn_b_h,
                "test_loongarch64_lasx_lasx_xvssrlrn_b_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlrn_h_w,
                "test_loongarch64_lasx_lasx_xvssrlrn_h_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlrn_w_d,
                "test_loongarch64_lasx_lasx_xvssrlrn_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrln_b_h,
                "test_loongarch64_lasx_lasx_xvssrln_b_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrln_h_w,
                "test_loongarch64_lasx_lasx_xvssrln_h_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrln_w_d,
                "test_loongarch64_lasx_lasx_xvssrln_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvextl_qu_du,
                "test_loongarch64_lasx_lasx_xvextl_qu_du",
            ),
            (
                test_loongarch64_lasx_lasx_vext2xv_h_b,
                "test_loongarch64_lasx_lasx_vext2xv_h_b",
            ),
            (
                test_loongarch64_lasx_lasx_vext2xv_w_h,
                "test_loongarch64_lasx_lasx_vext2xv_w_h",
            ),
            (
                test_loongarch64_lasx_lasx_vext2xv_d_w,
                "test_loongarch64_lasx_lasx_vext2xv_d_w",
            ),
            (
                test_loongarch64_lasx_lasx_vext2xv_w_b,
                "test_loongarch64_lasx_lasx_vext2xv_w_b",
            ),
            (
                test_loongarch64_lasx_lasx_vext2xv_d_h,
                "test_loongarch64_lasx_lasx_vext2xv_d_h",
            ),
            (
                test_loongarch64_lasx_lasx_vext2xv_d_b,
                "test_loongarch64_lasx_lasx_vext2xv_d_b",
            ),
            (
                test_loongarch64_lasx_lasx_vext2xv_hu_bu,
                "test_loongarch64_lasx_lasx_vext2xv_hu_bu",
            ),
            (
                test_loongarch64_lasx_lasx_vext2xv_wu_hu,
                "test_loongarch64_lasx_lasx_vext2xv_wu_hu",
            ),
            (
                test_loongarch64_lasx_lasx_vext2xv_du_wu,
                "test_loongarch64_lasx_lasx_vext2xv_du_wu",
            ),
            (
                test_loongarch64_lasx_lasx_vext2xv_wu_bu,
                "test_loongarch64_lasx_lasx_vext2xv_wu_bu",
            ),
            (
                test_loongarch64_lasx_lasx_vext2xv_du_hu,
                "test_loongarch64_lasx_lasx_vext2xv_du_hu",
            ),
            (
                test_loongarch64_lasx_lasx_vext2xv_du_bu,
                "test_loongarch64_lasx_lasx_vext2xv_du_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvpermi_q,
                "test_loongarch64_lasx_lasx_xvpermi_q",
            ),
            (
                test_loongarch64_lasx_lasx_xvpermi_d,
                "test_loongarch64_lasx_lasx_xvpermi_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvperm_w,
                "test_loongarch64_lasx_lasx_xvperm_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvldrepl_b,
                "test_loongarch64_lasx_lasx_xvldrepl_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvldrepl_h,
                "test_loongarch64_lasx_lasx_xvldrepl_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvldrepl_w,
                "test_loongarch64_lasx_lasx_xvldrepl_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvldrepl_d,
                "test_loongarch64_lasx_lasx_xvldrepl_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwev_q_d,
                "test_loongarch64_lasx_lasx_xvaddwev_q_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwev_d_w,
                "test_loongarch64_lasx_lasx_xvaddwev_d_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwev_w_h,
                "test_loongarch64_lasx_lasx_xvaddwev_w_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwev_h_b,
                "test_loongarch64_lasx_lasx_xvaddwev_h_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwev_q_du,
                "test_loongarch64_lasx_lasx_xvaddwev_q_du",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwev_d_wu,
                "test_loongarch64_lasx_lasx_xvaddwev_d_wu",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwev_w_hu,
                "test_loongarch64_lasx_lasx_xvaddwev_w_hu",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwev_h_bu,
                "test_loongarch64_lasx_lasx_xvaddwev_h_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubwev_q_d,
                "test_loongarch64_lasx_lasx_xvsubwev_q_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubwev_d_w,
                "test_loongarch64_lasx_lasx_xvsubwev_d_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubwev_w_h,
                "test_loongarch64_lasx_lasx_xvsubwev_w_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubwev_h_b,
                "test_loongarch64_lasx_lasx_xvsubwev_h_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubwev_q_du,
                "test_loongarch64_lasx_lasx_xvsubwev_q_du",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubwev_d_wu,
                "test_loongarch64_lasx_lasx_xvsubwev_d_wu",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubwev_w_hu,
                "test_loongarch64_lasx_lasx_xvsubwev_w_hu",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubwev_h_bu,
                "test_loongarch64_lasx_lasx_xvsubwev_h_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwev_q_d,
                "test_loongarch64_lasx_lasx_xvmulwev_q_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwev_d_w,
                "test_loongarch64_lasx_lasx_xvmulwev_d_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwev_w_h,
                "test_loongarch64_lasx_lasx_xvmulwev_w_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwev_h_b,
                "test_loongarch64_lasx_lasx_xvmulwev_h_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwev_q_du,
                "test_loongarch64_lasx_lasx_xvmulwev_q_du",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwev_d_wu,
                "test_loongarch64_lasx_lasx_xvmulwev_d_wu",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwev_w_hu,
                "test_loongarch64_lasx_lasx_xvmulwev_w_hu",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwev_h_bu,
                "test_loongarch64_lasx_lasx_xvmulwev_h_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwod_q_d,
                "test_loongarch64_lasx_lasx_xvaddwod_q_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwod_d_w,
                "test_loongarch64_lasx_lasx_xvaddwod_d_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwod_w_h,
                "test_loongarch64_lasx_lasx_xvaddwod_w_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwod_h_b,
                "test_loongarch64_lasx_lasx_xvaddwod_h_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwod_q_du,
                "test_loongarch64_lasx_lasx_xvaddwod_q_du",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwod_d_wu,
                "test_loongarch64_lasx_lasx_xvaddwod_d_wu",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwod_w_hu,
                "test_loongarch64_lasx_lasx_xvaddwod_w_hu",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwod_h_bu,
                "test_loongarch64_lasx_lasx_xvaddwod_h_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubwod_q_d,
                "test_loongarch64_lasx_lasx_xvsubwod_q_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubwod_d_w,
                "test_loongarch64_lasx_lasx_xvsubwod_d_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubwod_w_h,
                "test_loongarch64_lasx_lasx_xvsubwod_w_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubwod_h_b,
                "test_loongarch64_lasx_lasx_xvsubwod_h_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubwod_q_du,
                "test_loongarch64_lasx_lasx_xvsubwod_q_du",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubwod_d_wu,
                "test_loongarch64_lasx_lasx_xvsubwod_d_wu",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubwod_w_hu,
                "test_loongarch64_lasx_lasx_xvsubwod_w_hu",
            ),
            (
                test_loongarch64_lasx_lasx_xvsubwod_h_bu,
                "test_loongarch64_lasx_lasx_xvsubwod_h_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwod_q_d,
                "test_loongarch64_lasx_lasx_xvmulwod_q_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwod_d_w,
                "test_loongarch64_lasx_lasx_xvmulwod_d_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwod_w_h,
                "test_loongarch64_lasx_lasx_xvmulwod_w_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwod_h_b,
                "test_loongarch64_lasx_lasx_xvmulwod_h_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwod_q_du,
                "test_loongarch64_lasx_lasx_xvmulwod_q_du",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwod_d_wu,
                "test_loongarch64_lasx_lasx_xvmulwod_d_wu",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwod_w_hu,
                "test_loongarch64_lasx_lasx_xvmulwod_w_hu",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwod_h_bu,
                "test_loongarch64_lasx_lasx_xvmulwod_h_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwev_d_wu_w,
                "test_loongarch64_lasx_lasx_xvaddwev_d_wu_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwev_w_hu_h,
                "test_loongarch64_lasx_lasx_xvaddwev_w_hu_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwev_h_bu_b,
                "test_loongarch64_lasx_lasx_xvaddwev_h_bu_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwev_d_wu_w,
                "test_loongarch64_lasx_lasx_xvmulwev_d_wu_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwev_w_hu_h,
                "test_loongarch64_lasx_lasx_xvmulwev_w_hu_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwev_h_bu_b,
                "test_loongarch64_lasx_lasx_xvmulwev_h_bu_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwod_d_wu_w,
                "test_loongarch64_lasx_lasx_xvaddwod_d_wu_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwod_w_hu_h,
                "test_loongarch64_lasx_lasx_xvaddwod_w_hu_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwod_h_bu_b,
                "test_loongarch64_lasx_lasx_xvaddwod_h_bu_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwod_d_wu_w,
                "test_loongarch64_lasx_lasx_xvmulwod_d_wu_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwod_w_hu_h,
                "test_loongarch64_lasx_lasx_xvmulwod_w_hu_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwod_h_bu_b,
                "test_loongarch64_lasx_lasx_xvmulwod_h_bu_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvhaddw_q_d,
                "test_loongarch64_lasx_lasx_xvhaddw_q_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvhaddw_qu_du,
                "test_loongarch64_lasx_lasx_xvhaddw_qu_du",
            ),
            (
                test_loongarch64_lasx_lasx_xvhsubw_q_d,
                "test_loongarch64_lasx_lasx_xvhsubw_q_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvhsubw_qu_du,
                "test_loongarch64_lasx_lasx_xvhsubw_qu_du",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwev_q_d,
                "test_loongarch64_lasx_lasx_xvmaddwev_q_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwev_d_w,
                "test_loongarch64_lasx_lasx_xvmaddwev_d_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwev_w_h,
                "test_loongarch64_lasx_lasx_xvmaddwev_w_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwev_h_b,
                "test_loongarch64_lasx_lasx_xvmaddwev_h_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwev_q_du,
                "test_loongarch64_lasx_lasx_xvmaddwev_q_du",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwev_d_wu,
                "test_loongarch64_lasx_lasx_xvmaddwev_d_wu",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwev_w_hu,
                "test_loongarch64_lasx_lasx_xvmaddwev_w_hu",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwev_h_bu,
                "test_loongarch64_lasx_lasx_xvmaddwev_h_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwod_q_d,
                "test_loongarch64_lasx_lasx_xvmaddwod_q_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwod_d_w,
                "test_loongarch64_lasx_lasx_xvmaddwod_d_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwod_w_h,
                "test_loongarch64_lasx_lasx_xvmaddwod_w_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwod_h_b,
                "test_loongarch64_lasx_lasx_xvmaddwod_h_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwod_q_du,
                "test_loongarch64_lasx_lasx_xvmaddwod_q_du",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwod_d_wu,
                "test_loongarch64_lasx_lasx_xvmaddwod_d_wu",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwod_w_hu,
                "test_loongarch64_lasx_lasx_xvmaddwod_w_hu",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwod_h_bu,
                "test_loongarch64_lasx_lasx_xvmaddwod_h_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwev_q_du_d,
                "test_loongarch64_lasx_lasx_xvmaddwev_q_du_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwev_d_wu_w,
                "test_loongarch64_lasx_lasx_xvmaddwev_d_wu_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwev_w_hu_h,
                "test_loongarch64_lasx_lasx_xvmaddwev_w_hu_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwev_h_bu_b,
                "test_loongarch64_lasx_lasx_xvmaddwev_h_bu_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwod_q_du_d,
                "test_loongarch64_lasx_lasx_xvmaddwod_q_du_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwod_d_wu_w,
                "test_loongarch64_lasx_lasx_xvmaddwod_d_wu_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwod_w_hu_h,
                "test_loongarch64_lasx_lasx_xvmaddwod_w_hu_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvmaddwod_h_bu_b,
                "test_loongarch64_lasx_lasx_xvmaddwod_h_bu_b",
            ),
            (test_loongarch64_lasx_lasx_xvadd_q, "test_loongarch64_lasx_lasx_xvadd_q"),
            (test_loongarch64_lasx_lasx_xvsub_q, "test_loongarch64_lasx_lasx_xvsub_q"),
            (
                test_loongarch64_lasx_lasx_xvaddwev_q_du_d,
                "test_loongarch64_lasx_lasx_xvaddwev_q_du_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvaddwod_q_du_d,
                "test_loongarch64_lasx_lasx_xvaddwod_q_du_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwev_q_du_d,
                "test_loongarch64_lasx_lasx_xvmulwev_q_du_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvmulwod_q_du_d,
                "test_loongarch64_lasx_lasx_xvmulwod_q_du_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvmskgez_b,
                "test_loongarch64_lasx_lasx_xvmskgez_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvmsknz_b,
                "test_loongarch64_lasx_lasx_xvmsknz_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvexth_h_b,
                "test_loongarch64_lasx_lasx_xvexth_h_b",
            ),
            (
                test_loongarch64_lasx_lasx_xvexth_w_h,
                "test_loongarch64_lasx_lasx_xvexth_w_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvexth_d_w,
                "test_loongarch64_lasx_lasx_xvexth_d_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvexth_q_d,
                "test_loongarch64_lasx_lasx_xvexth_q_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvexth_hu_bu,
                "test_loongarch64_lasx_lasx_xvexth_hu_bu",
            ),
            (
                test_loongarch64_lasx_lasx_xvexth_wu_hu,
                "test_loongarch64_lasx_lasx_xvexth_wu_hu",
            ),
            (
                test_loongarch64_lasx_lasx_xvexth_du_wu,
                "test_loongarch64_lasx_lasx_xvexth_du_wu",
            ),
            (
                test_loongarch64_lasx_lasx_xvexth_qu_du,
                "test_loongarch64_lasx_lasx_xvexth_qu_du",
            ),
            (
                test_loongarch64_lasx_lasx_xvextl_q_d,
                "test_loongarch64_lasx_lasx_xvextl_q_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlni_b_h,
                "test_loongarch64_lasx_lasx_xvsrlni_b_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlni_h_w,
                "test_loongarch64_lasx_lasx_xvsrlni_h_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlni_w_d,
                "test_loongarch64_lasx_lasx_xvsrlni_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlni_d_q,
                "test_loongarch64_lasx_lasx_xvsrlni_d_q",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlrni_b_h,
                "test_loongarch64_lasx_lasx_xvsrlrni_b_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlrni_h_w,
                "test_loongarch64_lasx_lasx_xvsrlrni_h_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlrni_w_d,
                "test_loongarch64_lasx_lasx_xvsrlrni_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrlrni_d_q,
                "test_loongarch64_lasx_lasx_xvsrlrni_d_q",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlni_b_h,
                "test_loongarch64_lasx_lasx_xvssrlni_b_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlni_h_w,
                "test_loongarch64_lasx_lasx_xvssrlni_h_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlni_w_d,
                "test_loongarch64_lasx_lasx_xvssrlni_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlni_d_q,
                "test_loongarch64_lasx_lasx_xvssrlni_d_q",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlni_bu_h,
                "test_loongarch64_lasx_lasx_xvssrlni_bu_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlni_hu_w,
                "test_loongarch64_lasx_lasx_xvssrlni_hu_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlni_wu_d,
                "test_loongarch64_lasx_lasx_xvssrlni_wu_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlni_du_q,
                "test_loongarch64_lasx_lasx_xvssrlni_du_q",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlrni_b_h,
                "test_loongarch64_lasx_lasx_xvssrlrni_b_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlrni_h_w,
                "test_loongarch64_lasx_lasx_xvssrlrni_h_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlrni_w_d,
                "test_loongarch64_lasx_lasx_xvssrlrni_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlrni_d_q,
                "test_loongarch64_lasx_lasx_xvssrlrni_d_q",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlrni_bu_h,
                "test_loongarch64_lasx_lasx_xvssrlrni_bu_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlrni_hu_w,
                "test_loongarch64_lasx_lasx_xvssrlrni_hu_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlrni_wu_d,
                "test_loongarch64_lasx_lasx_xvssrlrni_wu_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrlrni_du_q,
                "test_loongarch64_lasx_lasx_xvssrlrni_du_q",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrani_b_h,
                "test_loongarch64_lasx_lasx_xvsrani_b_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrani_h_w,
                "test_loongarch64_lasx_lasx_xvsrani_h_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrani_w_d,
                "test_loongarch64_lasx_lasx_xvsrani_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrani_d_q,
                "test_loongarch64_lasx_lasx_xvsrani_d_q",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrarni_b_h,
                "test_loongarch64_lasx_lasx_xvsrarni_b_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrarni_h_w,
                "test_loongarch64_lasx_lasx_xvsrarni_h_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrarni_w_d,
                "test_loongarch64_lasx_lasx_xvsrarni_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvsrarni_d_q,
                "test_loongarch64_lasx_lasx_xvsrarni_d_q",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrani_b_h,
                "test_loongarch64_lasx_lasx_xvssrani_b_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrani_h_w,
                "test_loongarch64_lasx_lasx_xvssrani_h_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrani_w_d,
                "test_loongarch64_lasx_lasx_xvssrani_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrani_d_q,
                "test_loongarch64_lasx_lasx_xvssrani_d_q",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrani_bu_h,
                "test_loongarch64_lasx_lasx_xvssrani_bu_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrani_hu_w,
                "test_loongarch64_lasx_lasx_xvssrani_hu_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrani_wu_d,
                "test_loongarch64_lasx_lasx_xvssrani_wu_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrani_du_q,
                "test_loongarch64_lasx_lasx_xvssrani_du_q",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrarni_b_h,
                "test_loongarch64_lasx_lasx_xvssrarni_b_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrarni_h_w,
                "test_loongarch64_lasx_lasx_xvssrarni_h_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrarni_w_d,
                "test_loongarch64_lasx_lasx_xvssrarni_w_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrarni_d_q,
                "test_loongarch64_lasx_lasx_xvssrarni_d_q",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrarni_bu_h,
                "test_loongarch64_lasx_lasx_xvssrarni_bu_h",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrarni_hu_w,
                "test_loongarch64_lasx_lasx_xvssrarni_hu_w",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrarni_wu_d,
                "test_loongarch64_lasx_lasx_xvssrarni_wu_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvssrarni_du_q,
                "test_loongarch64_lasx_lasx_xvssrarni_du_q",
            ),
            (test_loongarch64_lasx_lasx_xbnz_b, "test_loongarch64_lasx_lasx_xbnz_b"),
            (test_loongarch64_lasx_lasx_xbnz_d, "test_loongarch64_lasx_lasx_xbnz_d"),
            (test_loongarch64_lasx_lasx_xbnz_h, "test_loongarch64_lasx_lasx_xbnz_h"),
            (test_loongarch64_lasx_lasx_xbnz_v, "test_loongarch64_lasx_lasx_xbnz_v"),
            (test_loongarch64_lasx_lasx_xbnz_w, "test_loongarch64_lasx_lasx_xbnz_w"),
            (test_loongarch64_lasx_lasx_xbz_b, "test_loongarch64_lasx_lasx_xbz_b"),
            (test_loongarch64_lasx_lasx_xbz_d, "test_loongarch64_lasx_lasx_xbz_d"),
            (test_loongarch64_lasx_lasx_xbz_h, "test_loongarch64_lasx_lasx_xbz_h"),
            (test_loongarch64_lasx_lasx_xbz_v, "test_loongarch64_lasx_lasx_xbz_v"),
            (test_loongarch64_lasx_lasx_xbz_w, "test_loongarch64_lasx_lasx_xbz_w"),
            (
                test_loongarch64_lasx_lasx_xvfcmp_caf_d,
                "test_loongarch64_lasx_lasx_xvfcmp_caf_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_caf_s,
                "test_loongarch64_lasx_lasx_xvfcmp_caf_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_ceq_d,
                "test_loongarch64_lasx_lasx_xvfcmp_ceq_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_ceq_s,
                "test_loongarch64_lasx_lasx_xvfcmp_ceq_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_cle_d,
                "test_loongarch64_lasx_lasx_xvfcmp_cle_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_cle_s,
                "test_loongarch64_lasx_lasx_xvfcmp_cle_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_clt_d,
                "test_loongarch64_lasx_lasx_xvfcmp_clt_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_clt_s,
                "test_loongarch64_lasx_lasx_xvfcmp_clt_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_cne_d,
                "test_loongarch64_lasx_lasx_xvfcmp_cne_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_cne_s,
                "test_loongarch64_lasx_lasx_xvfcmp_cne_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_cor_d,
                "test_loongarch64_lasx_lasx_xvfcmp_cor_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_cor_s,
                "test_loongarch64_lasx_lasx_xvfcmp_cor_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_cueq_d,
                "test_loongarch64_lasx_lasx_xvfcmp_cueq_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_cueq_s,
                "test_loongarch64_lasx_lasx_xvfcmp_cueq_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_cule_d,
                "test_loongarch64_lasx_lasx_xvfcmp_cule_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_cule_s,
                "test_loongarch64_lasx_lasx_xvfcmp_cule_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_cult_d,
                "test_loongarch64_lasx_lasx_xvfcmp_cult_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_cult_s,
                "test_loongarch64_lasx_lasx_xvfcmp_cult_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_cun_d,
                "test_loongarch64_lasx_lasx_xvfcmp_cun_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_cune_d,
                "test_loongarch64_lasx_lasx_xvfcmp_cune_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_cune_s,
                "test_loongarch64_lasx_lasx_xvfcmp_cune_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_cun_s,
                "test_loongarch64_lasx_lasx_xvfcmp_cun_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_saf_d,
                "test_loongarch64_lasx_lasx_xvfcmp_saf_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_saf_s,
                "test_loongarch64_lasx_lasx_xvfcmp_saf_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_seq_d,
                "test_loongarch64_lasx_lasx_xvfcmp_seq_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_seq_s,
                "test_loongarch64_lasx_lasx_xvfcmp_seq_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_sle_d,
                "test_loongarch64_lasx_lasx_xvfcmp_sle_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_sle_s,
                "test_loongarch64_lasx_lasx_xvfcmp_sle_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_slt_d,
                "test_loongarch64_lasx_lasx_xvfcmp_slt_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_slt_s,
                "test_loongarch64_lasx_lasx_xvfcmp_slt_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_sne_d,
                "test_loongarch64_lasx_lasx_xvfcmp_sne_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_sne_s,
                "test_loongarch64_lasx_lasx_xvfcmp_sne_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_sor_d,
                "test_loongarch64_lasx_lasx_xvfcmp_sor_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_sor_s,
                "test_loongarch64_lasx_lasx_xvfcmp_sor_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_sueq_d,
                "test_loongarch64_lasx_lasx_xvfcmp_sueq_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_sueq_s,
                "test_loongarch64_lasx_lasx_xvfcmp_sueq_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_sule_d,
                "test_loongarch64_lasx_lasx_xvfcmp_sule_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_sule_s,
                "test_loongarch64_lasx_lasx_xvfcmp_sule_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_sult_d,
                "test_loongarch64_lasx_lasx_xvfcmp_sult_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_sult_s,
                "test_loongarch64_lasx_lasx_xvfcmp_sult_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_sun_d,
                "test_loongarch64_lasx_lasx_xvfcmp_sun_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_sune_d,
                "test_loongarch64_lasx_lasx_xvfcmp_sune_d",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_sune_s,
                "test_loongarch64_lasx_lasx_xvfcmp_sune_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvfcmp_sun_s,
                "test_loongarch64_lasx_lasx_xvfcmp_sun_s",
            ),
            (
                test_loongarch64_lasx_lasx_xvpickve_d_f,
                "test_loongarch64_lasx_lasx_xvpickve_d_f",
            ),
            (
                test_loongarch64_lasx_lasx_xvpickve_w_f,
                "test_loongarch64_lasx_lasx_xvpickve_w_f",
            ),
            (
                test_loongarch64_lasx_lasx_cast_128_s,
                "test_loongarch64_lasx_lasx_cast_128_s",
            ),
            (
                test_loongarch64_lasx_lasx_cast_128_d,
                "test_loongarch64_lasx_lasx_cast_128_d",
            ),
            (
                test_loongarch64_lasx_lasx_cast_128,
                "test_loongarch64_lasx_lasx_cast_128",
            ),
            (
                test_loongarch64_lasx_lasx_concat_128_s,
                "test_loongarch64_lasx_lasx_concat_128_s",
            ),
            (
                test_loongarch64_lasx_lasx_concat_128_d,
                "test_loongarch64_lasx_lasx_concat_128_d",
            ),
            (
                test_loongarch64_lasx_lasx_concat_128,
                "test_loongarch64_lasx_lasx_concat_128",
            ),
            (
                test_loongarch64_lasx_lasx_extract_128_lo_s,
                "test_loongarch64_lasx_lasx_extract_128_lo_s",
            ),
            (
                test_loongarch64_lasx_lasx_extract_128_hi_s,
                "test_loongarch64_lasx_lasx_extract_128_hi_s",
            ),
            (
                test_loongarch64_lasx_lasx_extract_128_lo_d,
                "test_loongarch64_lasx_lasx_extract_128_lo_d",
            ),
            (
                test_loongarch64_lasx_lasx_extract_128_hi_d,
                "test_loongarch64_lasx_lasx_extract_128_hi_d",
            ),
            (
                test_loongarch64_lasx_lasx_extract_128_lo,
                "test_loongarch64_lasx_lasx_extract_128_lo",
            ),
            (
                test_loongarch64_lasx_lasx_extract_128_hi,
                "test_loongarch64_lasx_lasx_extract_128_hi",
            ),
            (
                test_loongarch64_lasx_lasx_insert_128_lo_s,
                "test_loongarch64_lasx_lasx_insert_128_lo_s",
            ),
            (
                test_loongarch64_lasx_lasx_insert_128_hi_s,
                "test_loongarch64_lasx_lasx_insert_128_hi_s",
            ),
            (
                test_loongarch64_lasx_lasx_insert_128_lo_d,
                "test_loongarch64_lasx_lasx_insert_128_lo_d",
            ),
            (
                test_loongarch64_lasx_lasx_insert_128_hi_d,
                "test_loongarch64_lasx_lasx_insert_128_hi_d",
            ),
            (
                test_loongarch64_lasx_lasx_insert_128_lo,
                "test_loongarch64_lasx_lasx_insert_128_lo",
            ),
            (
                test_loongarch64_lasx_lasx_insert_128_hi,
                "test_loongarch64_lasx_lasx_insert_128_hi",
            ),
        ]
    }
}
