use crate::diff::{self, Level};
use crate::image::{Image, Rgba8};
use crate::reference::render;
use crate::scene::Scene;
use crate::scenes::{self, build};
use crate::verify::{self, Backend, FrameTime, Prepared};

fn scene_image(name: &str, frame: u32) -> Image {
    render(&(scenes::find(name).unwrap().build)(frame))
}

#[test]
fn every_scene_renders_something_in_every_kind_of_frame() {
    for spec in scenes::catalogue() {
        for frame in [0, spec.frames / 2, spec.frames - 1] {
            let scene = (spec.build)(frame);
            let image = render(&scene);
            assert_eq!(
                (image.width, image.height),
                (scene.width, scene.height),
                "{}",
                spec.name
            );
        }
    }
}

#[test]
fn quad_grid_cells_are_filled_exactly_with_their_colour() {
    let image = scene_image("quad_grid", 0);
    for id in 0..256_u32 {
        let (x0, y0) = (id % 16 * 16, id / 16 * 16);
        for (dx, dy) in [(0, 0), (15, 0), (0, 15), (15, 15), (7, 8)] {
            assert_eq!(
                image.get(x0 + dx, y0 + dy),
                build::id_color(id),
                "cell {id} at ({dx}, {dy})"
            );
        }
    }
}

#[test]
fn texels_land_on_the_pixels_they_belong_to() {
    let image = scene_image("texel_identity", 0);
    let scene = (scenes::find("texel_identity").unwrap().build)(0);
    let (big, small) = (&scene.textures[0], &scene.textures[1]);
    let texel = |t: &crate::scene::Texture, x: u32, y: u32| t.texels[(y * t.width + x) as usize];
    for (x, y) in [(0, 0), (63, 0), (0, 63), (63, 63), (31, 17)] {
        assert_eq!(image.get(8 + x, 8 + y), texel(big, x, y), "1:1 at ({x}, {y})");
        assert_eq!(image.get(80 + x * 2, 8 + y * 2), texel(big, x, y), "2x at ({x}, {y})");
        assert_eq!(
            image.get(80 + x * 2 + 1, 8 + y * 2 + 1),
            texel(big, x, y),
            "2x at ({x}, {y})"
        );
    }
    for (x, y) in [(0, 0), (15, 0), (0, 15), (15, 15), (7, 9)] {
        for (dx, dy) in [(0, 0), (4, 4)] {
            assert_eq!(
                image.get(8 + x * 5 + dx, 140 + y * 5 + dy),
                texel(small, x, y),
                "5x at ({x}, {y})"
            );
        }
    }
}

#[test]
fn depth_decides_with_the_test_and_draw_order_without_it() {
    let image = scene_image("depth_order", 0);
    assert_eq!(
        image.get(50, 100),
        [230, 40, 40, 255],
        "with depth the nearest red quad is on top"
    );
    assert_eq!(image.get(80, 150), [40, 200, 60, 255], "green is nearer than blue");
    assert_eq!(
        image.get(128 + 50, 100),
        [40, 200, 60, 255],
        "without depth the last drawn quad wins"
    );
}

#[test]
fn what_is_outside_the_frame_is_not_drawn_and_a_huge_triangle_covers_it_all() {
    let image = scene_image("outside_viewport", 0);
    assert_eq!(image.get(5, 200), [0, 255, 0, 255]);
    assert_eq!(image.get(250, 5), [0, 0, 255, 255]);
    assert_eq!(image.get(128, 10), [90, 90, 90, 255]);
}

#[test]
fn solid_objects_cover_a_good_part_of_the_frame() {
    let image = scene_image("objects_3d", 10);
    let clear = (scenes::find("objects_3d").unwrap().build)(10).clear;
    let drawn = image.pixels.iter().filter(|&&p| p != clear).count();
    assert!(drawn * 100 > image.pixels.len() * 15, "only {drawn} px drawn");
}

#[test]
fn a_frame_equals_itself_at_every_level_and_a_black_hole_fails_only_where_it_should() {
    let image = scene_image("objects_3d", 3);
    let same = diff::compare(&image, &image).unwrap();
    for level in [Level::Exact, Level::Approximate, Level::blob()] {
        same.judge(level).unwrap();
    }

    let mut speck = image.clone();
    speck.set(100, 100, [0, 0, 0, 255]);
    let speck = diff::compare(&speck, &image).unwrap();
    speck.judge(Level::Exact).unwrap_err();
    speck.judge(Level::blob()).unwrap();

    let mut hole = image.clone();
    for y in 60..140 {
        for x in 60..140 {
            hole.set(x, y, [0, 0, 0, 255]);
        }
    }
    let hole = diff::compare(&hole, &image).unwrap();
    hole.judge(Level::blob()).unwrap_err();
    assert!(hole.largest_blob > 1000, "{}", hole.largest_blob);
}

#[test]
fn a_difference_is_off_by_one_only_within_the_exact_limit() {
    let image = scene_image("quad_grid", 0);
    let mut off = image.clone();
    off.set(3, 3, off.get(3, 3).map(|c| c.saturating_add(1)));
    diff::compare(&off, &image).unwrap().judge(Level::Exact).unwrap();
    off.set(3, 3, off.get(3, 3).map(|c| c.saturating_add(1)));
    diff::compare(&off, &image).unwrap().judge(Level::Exact).unwrap_err();
}

#[test]
fn comparing_frames_of_different_sizes_is_an_error() {
    diff::compare(&Image::new(2, 2, [0; 4]), &Image::new(3, 2, [0; 4])).unwrap_err();
}

/// Draws like the reference but replaces a rectangle of the frame with `fault`, as a driver that loses a vertex or a
/// texture would; the checks are only worth something if they notice
struct Faulty {
    area: (u32, u32, u32, u32),
    fault: Rgba8,
}

impl Backend for Faulty {
    fn label(&self) -> String {
        "faulty".into()
    }

    fn prepare<'a>(&'a self, scene: &Scene) -> Result<Box<dyn Prepared + 'a>, String> {
        Ok(Box::new(FaultyFrame {
            faulty: self,
            scene: scene.clone(),
            image: None,
        }))
    }
}

struct FaultyFrame<'a> {
    faulty: &'a Faulty,
    scene: Scene,
    image: Option<Image>,
}

impl Prepared for FaultyFrame<'_> {
    fn draw_frame(&mut self) -> Result<FrameTime, String> {
        let mut image = render(&self.scene);
        let (x0, y0, x1, y1) = self.faulty.area;
        for y in y0..y1 {
            for x in x0..x1 {
                image.set(x, y, self.faulty.fault);
            }
        }
        self.image = Some(image);
        Ok(FrameTime {
            cpu: std::time::Duration::ZERO,
            gpu: None,
        })
    }

    fn read(&mut self) -> Result<Image, String> {
        self.image.clone().ok_or_else(|| "nothing drawn".to_string())
    }
}

#[test]
fn a_backend_that_draws_a_black_rectangle_is_caught_in_every_scene_that_has_something_there() {
    let black = Faulty {
        area: (64, 64, 128, 128),
        fault: [0, 0, 0, 255],
    };
    for (name, frame) in [
        ("quad_grid", 0),
        ("texel_identity", 0),
        ("depth_order", 0),
        ("blend_alpha", 0),
        ("gradient", 0),
    ] {
        let spec = scenes::find(name).unwrap();
        let outcome = verify::verify(&black, &spec, frame, spec.level).unwrap();
        assert!(outcome.verdict.is_err(), "{name} did not notice a black rectangle");
    }
    let spec = scenes::find("objects_3d").unwrap();
    let outcome = verify::verify(&black, &spec, 20, spec.level).unwrap();
    assert!(
        outcome.verdict.is_err(),
        "objects_3d did not notice a black rectangle: {:?}",
        outcome.verdict
    );
}

#[test]
fn a_single_black_pixel_is_caught_by_the_exact_scenes_and_the_clean_backend_passes_all() {
    let speck = Faulty {
        area: (40, 40, 41, 41),
        fault: [255, 0, 255, 255],
    };
    let spec = scenes::find("quad_grid").unwrap();
    verify::verify(&speck, &spec, 0, spec.level)
        .unwrap()
        .verdict
        .unwrap_err();
    for spec in scenes::catalogue() {
        for frame in verify::sample_frames(&spec, 3) {
            let outcome = verify::verify(&verify::Cpu, &spec, frame, spec.level).unwrap();
            outcome
                .verdict
                .unwrap_or_else(|e| panic!("{} #{frame}: {e}", spec.name));
        }
    }
}

#[test]
fn sampled_frames_are_the_first_the_middle_and_the_last() {
    let spec = scenes::find("objects_3d").unwrap();
    assert_eq!(
        verify::sample_frames(&spec, 3),
        [0, (spec.frames - 1) / 2, spec.frames - 1]
    );
}

#[test]
fn a_timed_run_reports_its_statistics_and_catches_the_wrong_frames_among_them() {
    use crate::bench::{self, Options, Stop};
    let spec = scenes::find("objects_3d").unwrap();
    let scene = (spec.build)(0);
    let options = Options {
        stop: Stop::Frames(10),
        verify_every: 2,
    };
    let clean = bench::run(&verify::Cpu, &scene, spec.level, &options).unwrap();
    assert!(clean.passed(), "{}", clean.summary());
    assert_eq!((clean.cpu.frames, clean.verified), (10, 5));
    assert!(clean.cpu.median <= clean.cpu.p95 && clean.cpu.p95 <= clean.cpu.max);

    let black = Faulty {
        area: (60, 60, 160, 160),
        fault: [0, 0, 0, 255],
    };
    let broken = bench::run(&black, &scene, spec.level, &options).unwrap();
    assert!(!broken.passed());
    assert_eq!(broken.wrong_count, 5);
    assert!(broken.summary().contains("first wrong frame 2"));
}

#[test]
fn the_benchmark_scenes_grow_in_resolution_and_triangles() {
    let steps = scenes::bench_catalogue();
    assert_eq!(steps.len(), 4);
    let triangles = |s: &scenes::BenchScene| s.scene.draws.iter().map(|d| d.indices.len() / 3).sum::<usize>();
    assert!(
        steps
            .windows(2)
            .all(|w| triangles(&w[0]) < triangles(&w[1]) && w[0].scene.width < w[1].scene.width)
    );
    assert!(scenes::find_bench(&steps[2].name).is_some());
}
