mod cmpestra;
mod cmpestrc;
mod cmpestri;
mod cmpestrm;
mod cmpestro;
mod cmpestrs;
mod cmpestrz;
mod cmpgt;
mod cmpistra;
mod cmpistrc;
mod cmpistri;
mod cmpistrm;
mod cmpistro;
mod cmpistrs;
mod cmpistrz;
mod crc32;

use crate::cpu::auto_generated::x86::sse42::cmpestra::*;
use crate::cpu::auto_generated::x86::sse42::cmpestrc::*;
use crate::cpu::auto_generated::x86::sse42::cmpestri::*;
use crate::cpu::auto_generated::x86::sse42::cmpestrm::*;
use crate::cpu::auto_generated::x86::sse42::cmpestro::*;
use crate::cpu::auto_generated::x86::sse42::cmpestrs::*;
use crate::cpu::auto_generated::x86::sse42::cmpestrz::*;
use crate::cpu::auto_generated::x86::sse42::cmpgt::*;
use crate::cpu::auto_generated::x86::sse42::cmpistra::*;
use crate::cpu::auto_generated::x86::sse42::cmpistrc::*;
use crate::cpu::auto_generated::x86::sse42::cmpistri::*;
use crate::cpu::auto_generated::x86::sse42::cmpistrm::*;
use crate::cpu::auto_generated::x86::sse42::cmpistro::*;
use crate::cpu::auto_generated::x86::sse42::cmpistrs::*;
use crate::cpu::auto_generated::x86::sse42::cmpistrz::*;
use crate::cpu::auto_generated::x86::sse42::crc32::*;

use crate::cpu::{ExtensionTest, TestFunction};

#[allow(non_camel_case_types)]
pub struct SSE42;

impl ExtensionTest for SSE42 {
    fn get_name() -> &'static str {
        "x86::SSE42"
    }

    fn get_tests() -> &'static [(TestFunction, &'static str)] {
        &[
            (test_x86_sse42_mm_cmpistrm, "test_x86_sse42_mm_cmpistrm"),
            (test_x86_sse42_mm_cmpistrm_normal2, "test_x86_sse42_mm_cmpistrm_normal2"),
            (test_x86_sse42_mm_cmpistrm_normal3, "test_x86_sse42_mm_cmpistrm_normal3"),
            (
                test_x86_sse42_mm_cmpistrm_boundary_min,
                "test_x86_sse42_mm_cmpistrm_boundary_min",
            ),
            (
                test_x86_sse42_mm_cmpistrm_boundary_max,
                "test_x86_sse42_mm_cmpistrm_boundary_max",
            ),
            (
                test_x86_sse42_mm_cmpistrm_boundary_zero,
                "test_x86_sse42_mm_cmpistrm_boundary_zero",
            ),
            (
                test_x86_sse42_mm_cmpistrm_boundary_allones,
                "test_x86_sse42_mm_cmpistrm_boundary_allones",
            ),
            (
                test_x86_sse42_mm_cmpistrm_boundary_mixed,
                "test_x86_sse42_mm_cmpistrm_boundary_mixed",
            ),
            (
                test_x86_sse42_mm_cmpistrm_asym_min_max,
                "test_x86_sse42_mm_cmpistrm_asym_min_max",
            ),
            (
                test_x86_sse42_mm_cmpistrm_asym_max_min,
                "test_x86_sse42_mm_cmpistrm_asym_max_min",
            ),
            (test_x86_sse42_mm_cmpistrm_imm_1, "test_x86_sse42_mm_cmpistrm_imm_1"),
            (test_x86_sse42_mm_cmpistrm_imm_255, "test_x86_sse42_mm_cmpistrm_imm_255"),
            (test_x86_sse42_mm_cmpistrm_imm_31, "test_x86_sse42_mm_cmpistrm_imm_31"),
            (test_x86_sse42_mm_cmpistrm_imm_32, "test_x86_sse42_mm_cmpistrm_imm_32"),
            (test_x86_sse42_mm_cmpistri, "test_x86_sse42_mm_cmpistri"),
            (test_x86_sse42_mm_cmpistri_normal2, "test_x86_sse42_mm_cmpistri_normal2"),
            (test_x86_sse42_mm_cmpistri_normal3, "test_x86_sse42_mm_cmpistri_normal3"),
            (
                test_x86_sse42_mm_cmpistri_boundary_min,
                "test_x86_sse42_mm_cmpistri_boundary_min",
            ),
            (
                test_x86_sse42_mm_cmpistri_boundary_max,
                "test_x86_sse42_mm_cmpistri_boundary_max",
            ),
            (
                test_x86_sse42_mm_cmpistri_boundary_zero,
                "test_x86_sse42_mm_cmpistri_boundary_zero",
            ),
            (
                test_x86_sse42_mm_cmpistri_boundary_allones,
                "test_x86_sse42_mm_cmpistri_boundary_allones",
            ),
            (
                test_x86_sse42_mm_cmpistri_boundary_mixed,
                "test_x86_sse42_mm_cmpistri_boundary_mixed",
            ),
            (
                test_x86_sse42_mm_cmpistri_asym_min_max,
                "test_x86_sse42_mm_cmpistri_asym_min_max",
            ),
            (
                test_x86_sse42_mm_cmpistri_asym_max_min,
                "test_x86_sse42_mm_cmpistri_asym_max_min",
            ),
            (test_x86_sse42_mm_cmpistri_imm_1, "test_x86_sse42_mm_cmpistri_imm_1"),
            (test_x86_sse42_mm_cmpistri_imm_255, "test_x86_sse42_mm_cmpistri_imm_255"),
            (test_x86_sse42_mm_cmpistri_imm_31, "test_x86_sse42_mm_cmpistri_imm_31"),
            (test_x86_sse42_mm_cmpistri_imm_32, "test_x86_sse42_mm_cmpistri_imm_32"),
            (test_x86_sse42_mm_cmpistrz, "test_x86_sse42_mm_cmpistrz"),
            (test_x86_sse42_mm_cmpistrz_normal2, "test_x86_sse42_mm_cmpistrz_normal2"),
            (test_x86_sse42_mm_cmpistrz_normal3, "test_x86_sse42_mm_cmpistrz_normal3"),
            (
                test_x86_sse42_mm_cmpistrz_boundary_min,
                "test_x86_sse42_mm_cmpistrz_boundary_min",
            ),
            (
                test_x86_sse42_mm_cmpistrz_boundary_max,
                "test_x86_sse42_mm_cmpistrz_boundary_max",
            ),
            (
                test_x86_sse42_mm_cmpistrz_boundary_zero,
                "test_x86_sse42_mm_cmpistrz_boundary_zero",
            ),
            (
                test_x86_sse42_mm_cmpistrz_boundary_allones,
                "test_x86_sse42_mm_cmpistrz_boundary_allones",
            ),
            (
                test_x86_sse42_mm_cmpistrz_boundary_mixed,
                "test_x86_sse42_mm_cmpistrz_boundary_mixed",
            ),
            (
                test_x86_sse42_mm_cmpistrz_asym_min_max,
                "test_x86_sse42_mm_cmpistrz_asym_min_max",
            ),
            (
                test_x86_sse42_mm_cmpistrz_asym_max_min,
                "test_x86_sse42_mm_cmpistrz_asym_max_min",
            ),
            (test_x86_sse42_mm_cmpistrz_imm_1, "test_x86_sse42_mm_cmpistrz_imm_1"),
            (test_x86_sse42_mm_cmpistrz_imm_255, "test_x86_sse42_mm_cmpistrz_imm_255"),
            (test_x86_sse42_mm_cmpistrz_imm_31, "test_x86_sse42_mm_cmpistrz_imm_31"),
            (test_x86_sse42_mm_cmpistrz_imm_32, "test_x86_sse42_mm_cmpistrz_imm_32"),
            (test_x86_sse42_mm_cmpistrc, "test_x86_sse42_mm_cmpistrc"),
            (test_x86_sse42_mm_cmpistrc_normal2, "test_x86_sse42_mm_cmpistrc_normal2"),
            (test_x86_sse42_mm_cmpistrc_normal3, "test_x86_sse42_mm_cmpistrc_normal3"),
            (
                test_x86_sse42_mm_cmpistrc_boundary_min,
                "test_x86_sse42_mm_cmpistrc_boundary_min",
            ),
            (
                test_x86_sse42_mm_cmpistrc_boundary_max,
                "test_x86_sse42_mm_cmpistrc_boundary_max",
            ),
            (
                test_x86_sse42_mm_cmpistrc_boundary_zero,
                "test_x86_sse42_mm_cmpistrc_boundary_zero",
            ),
            (
                test_x86_sse42_mm_cmpistrc_boundary_allones,
                "test_x86_sse42_mm_cmpistrc_boundary_allones",
            ),
            (
                test_x86_sse42_mm_cmpistrc_boundary_mixed,
                "test_x86_sse42_mm_cmpistrc_boundary_mixed",
            ),
            (
                test_x86_sse42_mm_cmpistrc_asym_min_max,
                "test_x86_sse42_mm_cmpistrc_asym_min_max",
            ),
            (
                test_x86_sse42_mm_cmpistrc_asym_max_min,
                "test_x86_sse42_mm_cmpistrc_asym_max_min",
            ),
            (test_x86_sse42_mm_cmpistrc_imm_1, "test_x86_sse42_mm_cmpistrc_imm_1"),
            (test_x86_sse42_mm_cmpistrc_imm_255, "test_x86_sse42_mm_cmpistrc_imm_255"),
            (test_x86_sse42_mm_cmpistrc_imm_31, "test_x86_sse42_mm_cmpistrc_imm_31"),
            (test_x86_sse42_mm_cmpistrc_imm_32, "test_x86_sse42_mm_cmpistrc_imm_32"),
            (test_x86_sse42_mm_cmpistrs, "test_x86_sse42_mm_cmpistrs"),
            (test_x86_sse42_mm_cmpistrs_normal2, "test_x86_sse42_mm_cmpistrs_normal2"),
            (test_x86_sse42_mm_cmpistrs_normal3, "test_x86_sse42_mm_cmpistrs_normal3"),
            (
                test_x86_sse42_mm_cmpistrs_boundary_min,
                "test_x86_sse42_mm_cmpistrs_boundary_min",
            ),
            (
                test_x86_sse42_mm_cmpistrs_boundary_max,
                "test_x86_sse42_mm_cmpistrs_boundary_max",
            ),
            (
                test_x86_sse42_mm_cmpistrs_boundary_zero,
                "test_x86_sse42_mm_cmpistrs_boundary_zero",
            ),
            (
                test_x86_sse42_mm_cmpistrs_boundary_allones,
                "test_x86_sse42_mm_cmpistrs_boundary_allones",
            ),
            (
                test_x86_sse42_mm_cmpistrs_boundary_mixed,
                "test_x86_sse42_mm_cmpistrs_boundary_mixed",
            ),
            (
                test_x86_sse42_mm_cmpistrs_asym_min_max,
                "test_x86_sse42_mm_cmpistrs_asym_min_max",
            ),
            (
                test_x86_sse42_mm_cmpistrs_asym_max_min,
                "test_x86_sse42_mm_cmpistrs_asym_max_min",
            ),
            (test_x86_sse42_mm_cmpistrs_imm_1, "test_x86_sse42_mm_cmpistrs_imm_1"),
            (test_x86_sse42_mm_cmpistrs_imm_255, "test_x86_sse42_mm_cmpistrs_imm_255"),
            (test_x86_sse42_mm_cmpistrs_imm_31, "test_x86_sse42_mm_cmpistrs_imm_31"),
            (test_x86_sse42_mm_cmpistrs_imm_32, "test_x86_sse42_mm_cmpistrs_imm_32"),
            (test_x86_sse42_mm_cmpistro, "test_x86_sse42_mm_cmpistro"),
            (test_x86_sse42_mm_cmpistro_normal2, "test_x86_sse42_mm_cmpistro_normal2"),
            (test_x86_sse42_mm_cmpistro_normal3, "test_x86_sse42_mm_cmpistro_normal3"),
            (
                test_x86_sse42_mm_cmpistro_boundary_min,
                "test_x86_sse42_mm_cmpistro_boundary_min",
            ),
            (
                test_x86_sse42_mm_cmpistro_boundary_max,
                "test_x86_sse42_mm_cmpistro_boundary_max",
            ),
            (
                test_x86_sse42_mm_cmpistro_boundary_zero,
                "test_x86_sse42_mm_cmpistro_boundary_zero",
            ),
            (
                test_x86_sse42_mm_cmpistro_boundary_allones,
                "test_x86_sse42_mm_cmpistro_boundary_allones",
            ),
            (
                test_x86_sse42_mm_cmpistro_boundary_mixed,
                "test_x86_sse42_mm_cmpistro_boundary_mixed",
            ),
            (
                test_x86_sse42_mm_cmpistro_asym_min_max,
                "test_x86_sse42_mm_cmpistro_asym_min_max",
            ),
            (
                test_x86_sse42_mm_cmpistro_asym_max_min,
                "test_x86_sse42_mm_cmpistro_asym_max_min",
            ),
            (test_x86_sse42_mm_cmpistro_imm_1, "test_x86_sse42_mm_cmpistro_imm_1"),
            (test_x86_sse42_mm_cmpistro_imm_255, "test_x86_sse42_mm_cmpistro_imm_255"),
            (test_x86_sse42_mm_cmpistro_imm_31, "test_x86_sse42_mm_cmpistro_imm_31"),
            (test_x86_sse42_mm_cmpistro_imm_32, "test_x86_sse42_mm_cmpistro_imm_32"),
            (test_x86_sse42_mm_cmpistra, "test_x86_sse42_mm_cmpistra"),
            (test_x86_sse42_mm_cmpistra_normal2, "test_x86_sse42_mm_cmpistra_normal2"),
            (test_x86_sse42_mm_cmpistra_normal3, "test_x86_sse42_mm_cmpistra_normal3"),
            (
                test_x86_sse42_mm_cmpistra_boundary_min,
                "test_x86_sse42_mm_cmpistra_boundary_min",
            ),
            (
                test_x86_sse42_mm_cmpistra_boundary_max,
                "test_x86_sse42_mm_cmpistra_boundary_max",
            ),
            (
                test_x86_sse42_mm_cmpistra_boundary_zero,
                "test_x86_sse42_mm_cmpistra_boundary_zero",
            ),
            (
                test_x86_sse42_mm_cmpistra_boundary_allones,
                "test_x86_sse42_mm_cmpistra_boundary_allones",
            ),
            (
                test_x86_sse42_mm_cmpistra_boundary_mixed,
                "test_x86_sse42_mm_cmpistra_boundary_mixed",
            ),
            (
                test_x86_sse42_mm_cmpistra_asym_min_max,
                "test_x86_sse42_mm_cmpistra_asym_min_max",
            ),
            (
                test_x86_sse42_mm_cmpistra_asym_max_min,
                "test_x86_sse42_mm_cmpistra_asym_max_min",
            ),
            (test_x86_sse42_mm_cmpistra_imm_1, "test_x86_sse42_mm_cmpistra_imm_1"),
            (test_x86_sse42_mm_cmpistra_imm_255, "test_x86_sse42_mm_cmpistra_imm_255"),
            (test_x86_sse42_mm_cmpistra_imm_31, "test_x86_sse42_mm_cmpistra_imm_31"),
            (test_x86_sse42_mm_cmpistra_imm_32, "test_x86_sse42_mm_cmpistra_imm_32"),
            (test_x86_sse42_mm_cmpestrm, "test_x86_sse42_mm_cmpestrm"),
            (test_x86_sse42_mm_cmpestrm_normal2, "test_x86_sse42_mm_cmpestrm_normal2"),
            (test_x86_sse42_mm_cmpestrm_normal3, "test_x86_sse42_mm_cmpestrm_normal3"),
            (
                test_x86_sse42_mm_cmpestrm_boundary_min,
                "test_x86_sse42_mm_cmpestrm_boundary_min",
            ),
            (
                test_x86_sse42_mm_cmpestrm_boundary_max,
                "test_x86_sse42_mm_cmpestrm_boundary_max",
            ),
            (
                test_x86_sse42_mm_cmpestrm_boundary_zero,
                "test_x86_sse42_mm_cmpestrm_boundary_zero",
            ),
            (
                test_x86_sse42_mm_cmpestrm_boundary_allones,
                "test_x86_sse42_mm_cmpestrm_boundary_allones",
            ),
            (
                test_x86_sse42_mm_cmpestrm_boundary_mixed,
                "test_x86_sse42_mm_cmpestrm_boundary_mixed",
            ),
            (
                test_x86_sse42_mm_cmpestrm_asym_min_max,
                "test_x86_sse42_mm_cmpestrm_asym_min_max",
            ),
            (
                test_x86_sse42_mm_cmpestrm_asym_max_min,
                "test_x86_sse42_mm_cmpestrm_asym_max_min",
            ),
            (test_x86_sse42_mm_cmpestrm_imm_1, "test_x86_sse42_mm_cmpestrm_imm_1"),
            (test_x86_sse42_mm_cmpestrm_imm_255, "test_x86_sse42_mm_cmpestrm_imm_255"),
            (test_x86_sse42_mm_cmpestrm_imm_31, "test_x86_sse42_mm_cmpestrm_imm_31"),
            (test_x86_sse42_mm_cmpestrm_imm_32, "test_x86_sse42_mm_cmpestrm_imm_32"),
            (test_x86_sse42_mm_cmpestri, "test_x86_sse42_mm_cmpestri"),
            (test_x86_sse42_mm_cmpestri_normal2, "test_x86_sse42_mm_cmpestri_normal2"),
            (test_x86_sse42_mm_cmpestri_normal3, "test_x86_sse42_mm_cmpestri_normal3"),
            (
                test_x86_sse42_mm_cmpestri_boundary_min,
                "test_x86_sse42_mm_cmpestri_boundary_min",
            ),
            (
                test_x86_sse42_mm_cmpestri_boundary_max,
                "test_x86_sse42_mm_cmpestri_boundary_max",
            ),
            (
                test_x86_sse42_mm_cmpestri_boundary_zero,
                "test_x86_sse42_mm_cmpestri_boundary_zero",
            ),
            (
                test_x86_sse42_mm_cmpestri_boundary_allones,
                "test_x86_sse42_mm_cmpestri_boundary_allones",
            ),
            (
                test_x86_sse42_mm_cmpestri_boundary_mixed,
                "test_x86_sse42_mm_cmpestri_boundary_mixed",
            ),
            (
                test_x86_sse42_mm_cmpestri_asym_min_max,
                "test_x86_sse42_mm_cmpestri_asym_min_max",
            ),
            (
                test_x86_sse42_mm_cmpestri_asym_max_min,
                "test_x86_sse42_mm_cmpestri_asym_max_min",
            ),
            (test_x86_sse42_mm_cmpestri_imm_1, "test_x86_sse42_mm_cmpestri_imm_1"),
            (test_x86_sse42_mm_cmpestri_imm_255, "test_x86_sse42_mm_cmpestri_imm_255"),
            (test_x86_sse42_mm_cmpestri_imm_31, "test_x86_sse42_mm_cmpestri_imm_31"),
            (test_x86_sse42_mm_cmpestri_imm_32, "test_x86_sse42_mm_cmpestri_imm_32"),
            (test_x86_sse42_mm_cmpestrz, "test_x86_sse42_mm_cmpestrz"),
            (test_x86_sse42_mm_cmpestrz_normal2, "test_x86_sse42_mm_cmpestrz_normal2"),
            (test_x86_sse42_mm_cmpestrz_normal3, "test_x86_sse42_mm_cmpestrz_normal3"),
            (
                test_x86_sse42_mm_cmpestrz_boundary_min,
                "test_x86_sse42_mm_cmpestrz_boundary_min",
            ),
            (
                test_x86_sse42_mm_cmpestrz_boundary_max,
                "test_x86_sse42_mm_cmpestrz_boundary_max",
            ),
            (
                test_x86_sse42_mm_cmpestrz_boundary_zero,
                "test_x86_sse42_mm_cmpestrz_boundary_zero",
            ),
            (
                test_x86_sse42_mm_cmpestrz_boundary_allones,
                "test_x86_sse42_mm_cmpestrz_boundary_allones",
            ),
            (
                test_x86_sse42_mm_cmpestrz_boundary_mixed,
                "test_x86_sse42_mm_cmpestrz_boundary_mixed",
            ),
            (
                test_x86_sse42_mm_cmpestrz_asym_min_max,
                "test_x86_sse42_mm_cmpestrz_asym_min_max",
            ),
            (
                test_x86_sse42_mm_cmpestrz_asym_max_min,
                "test_x86_sse42_mm_cmpestrz_asym_max_min",
            ),
            (test_x86_sse42_mm_cmpestrz_imm_1, "test_x86_sse42_mm_cmpestrz_imm_1"),
            (test_x86_sse42_mm_cmpestrz_imm_255, "test_x86_sse42_mm_cmpestrz_imm_255"),
            (test_x86_sse42_mm_cmpestrz_imm_31, "test_x86_sse42_mm_cmpestrz_imm_31"),
            (test_x86_sse42_mm_cmpestrz_imm_32, "test_x86_sse42_mm_cmpestrz_imm_32"),
            (test_x86_sse42_mm_cmpestrc, "test_x86_sse42_mm_cmpestrc"),
            (test_x86_sse42_mm_cmpestrc_normal2, "test_x86_sse42_mm_cmpestrc_normal2"),
            (test_x86_sse42_mm_cmpestrc_normal3, "test_x86_sse42_mm_cmpestrc_normal3"),
            (
                test_x86_sse42_mm_cmpestrc_boundary_min,
                "test_x86_sse42_mm_cmpestrc_boundary_min",
            ),
            (
                test_x86_sse42_mm_cmpestrc_boundary_max,
                "test_x86_sse42_mm_cmpestrc_boundary_max",
            ),
            (
                test_x86_sse42_mm_cmpestrc_boundary_zero,
                "test_x86_sse42_mm_cmpestrc_boundary_zero",
            ),
            (
                test_x86_sse42_mm_cmpestrc_boundary_allones,
                "test_x86_sse42_mm_cmpestrc_boundary_allones",
            ),
            (
                test_x86_sse42_mm_cmpestrc_boundary_mixed,
                "test_x86_sse42_mm_cmpestrc_boundary_mixed",
            ),
            (
                test_x86_sse42_mm_cmpestrc_asym_min_max,
                "test_x86_sse42_mm_cmpestrc_asym_min_max",
            ),
            (
                test_x86_sse42_mm_cmpestrc_asym_max_min,
                "test_x86_sse42_mm_cmpestrc_asym_max_min",
            ),
            (test_x86_sse42_mm_cmpestrc_imm_1, "test_x86_sse42_mm_cmpestrc_imm_1"),
            (test_x86_sse42_mm_cmpestrc_imm_255, "test_x86_sse42_mm_cmpestrc_imm_255"),
            (test_x86_sse42_mm_cmpestrc_imm_31, "test_x86_sse42_mm_cmpestrc_imm_31"),
            (test_x86_sse42_mm_cmpestrc_imm_32, "test_x86_sse42_mm_cmpestrc_imm_32"),
            (test_x86_sse42_mm_cmpestrs, "test_x86_sse42_mm_cmpestrs"),
            (test_x86_sse42_mm_cmpestrs_normal2, "test_x86_sse42_mm_cmpestrs_normal2"),
            (test_x86_sse42_mm_cmpestrs_normal3, "test_x86_sse42_mm_cmpestrs_normal3"),
            (
                test_x86_sse42_mm_cmpestrs_boundary_min,
                "test_x86_sse42_mm_cmpestrs_boundary_min",
            ),
            (
                test_x86_sse42_mm_cmpestrs_boundary_max,
                "test_x86_sse42_mm_cmpestrs_boundary_max",
            ),
            (
                test_x86_sse42_mm_cmpestrs_boundary_zero,
                "test_x86_sse42_mm_cmpestrs_boundary_zero",
            ),
            (
                test_x86_sse42_mm_cmpestrs_boundary_allones,
                "test_x86_sse42_mm_cmpestrs_boundary_allones",
            ),
            (
                test_x86_sse42_mm_cmpestrs_boundary_mixed,
                "test_x86_sse42_mm_cmpestrs_boundary_mixed",
            ),
            (
                test_x86_sse42_mm_cmpestrs_asym_min_max,
                "test_x86_sse42_mm_cmpestrs_asym_min_max",
            ),
            (
                test_x86_sse42_mm_cmpestrs_asym_max_min,
                "test_x86_sse42_mm_cmpestrs_asym_max_min",
            ),
            (test_x86_sse42_mm_cmpestrs_imm_1, "test_x86_sse42_mm_cmpestrs_imm_1"),
            (test_x86_sse42_mm_cmpestrs_imm_255, "test_x86_sse42_mm_cmpestrs_imm_255"),
            (test_x86_sse42_mm_cmpestrs_imm_31, "test_x86_sse42_mm_cmpestrs_imm_31"),
            (test_x86_sse42_mm_cmpestrs_imm_32, "test_x86_sse42_mm_cmpestrs_imm_32"),
            (test_x86_sse42_mm_cmpestro, "test_x86_sse42_mm_cmpestro"),
            (test_x86_sse42_mm_cmpestro_normal2, "test_x86_sse42_mm_cmpestro_normal2"),
            (test_x86_sse42_mm_cmpestro_normal3, "test_x86_sse42_mm_cmpestro_normal3"),
            (
                test_x86_sse42_mm_cmpestro_boundary_min,
                "test_x86_sse42_mm_cmpestro_boundary_min",
            ),
            (
                test_x86_sse42_mm_cmpestro_boundary_max,
                "test_x86_sse42_mm_cmpestro_boundary_max",
            ),
            (
                test_x86_sse42_mm_cmpestro_boundary_zero,
                "test_x86_sse42_mm_cmpestro_boundary_zero",
            ),
            (
                test_x86_sse42_mm_cmpestro_boundary_allones,
                "test_x86_sse42_mm_cmpestro_boundary_allones",
            ),
            (
                test_x86_sse42_mm_cmpestro_boundary_mixed,
                "test_x86_sse42_mm_cmpestro_boundary_mixed",
            ),
            (
                test_x86_sse42_mm_cmpestro_asym_min_max,
                "test_x86_sse42_mm_cmpestro_asym_min_max",
            ),
            (
                test_x86_sse42_mm_cmpestro_asym_max_min,
                "test_x86_sse42_mm_cmpestro_asym_max_min",
            ),
            (test_x86_sse42_mm_cmpestro_imm_1, "test_x86_sse42_mm_cmpestro_imm_1"),
            (test_x86_sse42_mm_cmpestro_imm_255, "test_x86_sse42_mm_cmpestro_imm_255"),
            (test_x86_sse42_mm_cmpestro_imm_31, "test_x86_sse42_mm_cmpestro_imm_31"),
            (test_x86_sse42_mm_cmpestro_imm_32, "test_x86_sse42_mm_cmpestro_imm_32"),
            (test_x86_sse42_mm_cmpestra, "test_x86_sse42_mm_cmpestra"),
            (test_x86_sse42_mm_cmpestra_normal2, "test_x86_sse42_mm_cmpestra_normal2"),
            (test_x86_sse42_mm_cmpestra_normal3, "test_x86_sse42_mm_cmpestra_normal3"),
            (
                test_x86_sse42_mm_cmpestra_boundary_min,
                "test_x86_sse42_mm_cmpestra_boundary_min",
            ),
            (
                test_x86_sse42_mm_cmpestra_boundary_max,
                "test_x86_sse42_mm_cmpestra_boundary_max",
            ),
            (
                test_x86_sse42_mm_cmpestra_boundary_zero,
                "test_x86_sse42_mm_cmpestra_boundary_zero",
            ),
            (
                test_x86_sse42_mm_cmpestra_boundary_allones,
                "test_x86_sse42_mm_cmpestra_boundary_allones",
            ),
            (
                test_x86_sse42_mm_cmpestra_boundary_mixed,
                "test_x86_sse42_mm_cmpestra_boundary_mixed",
            ),
            (
                test_x86_sse42_mm_cmpestra_asym_min_max,
                "test_x86_sse42_mm_cmpestra_asym_min_max",
            ),
            (
                test_x86_sse42_mm_cmpestra_asym_max_min,
                "test_x86_sse42_mm_cmpestra_asym_max_min",
            ),
            (test_x86_sse42_mm_cmpestra_imm_1, "test_x86_sse42_mm_cmpestra_imm_1"),
            (test_x86_sse42_mm_cmpestra_imm_255, "test_x86_sse42_mm_cmpestra_imm_255"),
            (test_x86_sse42_mm_cmpestra_imm_31, "test_x86_sse42_mm_cmpestra_imm_31"),
            (test_x86_sse42_mm_cmpestra_imm_32, "test_x86_sse42_mm_cmpestra_imm_32"),
            (test_x86_sse42_mm_crc32_u8, "test_x86_sse42_mm_crc32_u8"),
            (test_x86_sse42_mm_crc32_u16, "test_x86_sse42_mm_crc32_u16"),
            (test_x86_sse42_mm_crc32_u32, "test_x86_sse42_mm_crc32_u32"),
            (test_x86_sse42_mm_cmpgt_epi64, "test_x86_sse42_mm_cmpgt_epi64"),
            (
                test_x86_sse42_mm_cmpgt_epi64_normal2,
                "test_x86_sse42_mm_cmpgt_epi64_normal2",
            ),
            (
                test_x86_sse42_mm_cmpgt_epi64_normal3,
                "test_x86_sse42_mm_cmpgt_epi64_normal3",
            ),
            (
                test_x86_sse42_mm_cmpgt_epi64_boundary_min,
                "test_x86_sse42_mm_cmpgt_epi64_boundary_min",
            ),
            (
                test_x86_sse42_mm_cmpgt_epi64_boundary_max,
                "test_x86_sse42_mm_cmpgt_epi64_boundary_max",
            ),
            (
                test_x86_sse42_mm_cmpgt_epi64_boundary_zero,
                "test_x86_sse42_mm_cmpgt_epi64_boundary_zero",
            ),
            (
                test_x86_sse42_mm_cmpgt_epi64_boundary_allones,
                "test_x86_sse42_mm_cmpgt_epi64_boundary_allones",
            ),
            (
                test_x86_sse42_mm_cmpgt_epi64_boundary_mixed,
                "test_x86_sse42_mm_cmpgt_epi64_boundary_mixed",
            ),
            (
                test_x86_sse42_mm_cmpgt_epi64_asym_min_max,
                "test_x86_sse42_mm_cmpgt_epi64_asym_min_max",
            ),
            (
                test_x86_sse42_mm_cmpgt_epi64_asym_max_min,
                "test_x86_sse42_mm_cmpgt_epi64_asym_max_min",
            ),
        ]
    }
}
