mod math;
mod mesh;
mod model;
mod models;
mod obj;
mod palettes;
mod platform;
mod png;
mod render;

use std::env;
use std::f32::consts::PI;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant};

use crate::mesh::Mesh;
use crate::model::AsciiModel;
use crate::obj::ObjModel;
use crate::palettes::thermal::ThermalPalette;
use crate::palettes::{all_palettes, find_palette};
use crate::platform::{RUNNING, TerminalGuard, terminal_size};
use crate::render::ascii::AsciiPresenter;
use crate::render::solid::SolidPresenter;
use crate::render::weights::WeightsPresenter;
use crate::render::{FramePresenter, Rasterizer};

const DEFAULT_USE_COLOR: bool = true;
const DEFAULT_ROTATION_SPEED: f32 = 0.85;
const DEFAULT_PART_SPEED: f32 = 1.15;
const DEFAULT_TARGET_FPS: u64 = 24;

/// Runtime rendering configuration parsed from command-line flags.
struct Config {
    model_name: String,
    obj_path: Option<String>,
    list_models: bool,
    style_name: String,
    palette_name: String,
    use_color: bool,
    fps: u64,
    rotation_speed: f32,
    part_speed: f32,
    scale_override: Option<f32>,
    tilt_override: Option<f32>,
    snapshot_deg: Option<f32>,
    snapshot_size: Option<(usize, usize)>,
    export_svg: Option<String>,
    export_png: Option<String>,
    export_obj: Option<String>,
    svg_stdout: bool,
    svg_transparent: bool,
}

/// Parses command-line arguments for model selection, render style, palette, animation speeds, and exports.
fn parse_args() -> Config {
    let mut cfg = Config {
        model_name: String::from("cervantes"),
        obj_path: None,
        list_models: false,
        style_name: String::from("ascii"),
        palette_name: String::from("thermal"),
        use_color: DEFAULT_USE_COLOR,
        fps: DEFAULT_TARGET_FPS,
        rotation_speed: DEFAULT_ROTATION_SPEED,
        part_speed: DEFAULT_PART_SPEED,
        scale_override: None,
        tilt_override: None,
        snapshot_deg: None,
        snapshot_size: None,
        export_svg: None,
        export_png: None,
        export_obj: None,
        svg_stdout: false,
        svg_transparent: false,
    };

    let mut style_explicit = false;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--model" | "-m" => {
                if let Some(name) = args.next() {
                    if name.to_ascii_lowercase().ends_with(".obj") {
                        cfg.obj_path = Some(name);
                    } else {
                        cfg.model_name = name;
                    }
                }
            }
            "--obj" => {
                if let Some(path) = args.next() {
                    cfg.obj_path = Some(path);
                }
            }
            "--style" | "-s" => {
                if let Some(val) = args.next() {
                    cfg.style_name = val;
                    style_explicit = true;
                }
            }
            "--weights" | "--pesos" | "--matrix" => {
                cfg.style_name = String::from("weights");
                style_explicit = true;
            }
            "--solid" | "--clean" | "--limpio" => {
                cfg.style_name = String::from("solid");
                style_explicit = true;
            }
            "--palette" | "-p" => {
                if let Some(val) = args.next() {
                    cfg.palette_name = val;
                }
            }
            "--list" | "-l" => cfg.list_models = true,
            "--ascii" | "--no-color" => cfg.use_color = false,
            "--color" => cfg.use_color = true,
            "--speed" => {
                if let Some(v) = args.next().and_then(|s| s.parse::<f32>().ok()) {
                    cfg.rotation_speed = v;
                }
            }
            "--fps" => {
                if let Some(v) = args.next().and_then(|s| s.parse::<u64>().ok()) {
                    cfg.fps = v.clamp(1, 120);
                }
            }
            "--blade-speed" | "--part-speed" => {
                if let Some(v) = args.next().and_then(|s| s.parse::<f32>().ok()) {
                    cfg.part_speed = v;
                }
            }
            "--scale" => {
                if let Some(v) = args.next().and_then(|s| s.parse::<f32>().ok()) {
                    cfg.scale_override = Some(v.clamp(0.4, 2.2));
                }
            }
            "--tilt" => {
                if let Some(v) = args.next().and_then(|s| s.parse::<f32>().ok()) {
                    cfg.tilt_override = Some(v.to_radians());
                }
            }
            "--snapshot" => {
                if let Some(v) = args.next().and_then(|s| s.parse::<f32>().ok()) {
                    cfg.snapshot_deg = Some(v);
                }
            }
            "--size" => {
                if let Some(v) = args.next() {
                    if let Some((ws, hs)) = v.split_once('x') {
                        if let (Ok(w), Ok(h)) = (ws.parse::<usize>(), hs.parse::<usize>()) {
                            cfg.snapshot_size = Some((w.clamp(16, 2048), h.clamp(12, 2048)));
                        }
                    }
                }
            }
            "--export-svg" => {
                if let Some(path) = args.next() {
                    cfg.export_svg = Some(path);
                    if !style_explicit {
                        cfg.style_name = String::from("weights");
                    }
                }
            }
            "--export-png" => {
                if let Some(path) = args.next() {
                    cfg.export_png = Some(path);
                    if !style_explicit {
                        cfg.style_name = String::from("solid");
                    }
                }
            }
            "--export-obj" => {
                if let Some(path) = args.next() {
                    cfg.export_obj = Some(path);
                }
            }
            "--svg" => {
                cfg.svg_stdout = true;
                if !style_explicit {
                    cfg.style_name = String::from("weights");
                }
            }
            "--transparent" => cfg.svg_transparent = true,
            _ => {
                if !arg.starts_with('-') && arg.to_ascii_lowercase().ends_with(".obj") {
                    cfg.obj_path = Some(arg);
                }
            }
        }
    }

    cfg
}

/// Instantiates the concrete `FramePresenter` strategy selected by CLI options.
fn build_presenter(cfg: &Config) -> Box<dyn FramePresenter> {
    match cfg.style_name.to_ascii_lowercase().as_str() {
        "weights" | "weight" | "matrix" | "tensor" | "pesos" | "blocks" => {
            let palette =
                find_palette(&cfg.palette_name).unwrap_or_else(|| Box::new(ThermalPalette));
            Box::new(WeightsPresenter::new(palette.as_ref(), cfg.use_color))
        }
        "solid" | "clean" | "limpio" | "rgb" | "color" => Box::new(SolidPresenter),
        _ => Box::new(AsciiPresenter::new(cfg.use_color)),
    }
}

/// Prints all registered 3D models, render styles, palettes, and CLI flags to stdout.
fn print_registered_models() {
    println!("Available 3D models (--model <id>):");
    for model in models::all_models() {
        let aliases = model.aliases().join(", ");
        println!(
            "  {:<12} {} [aliases: {}]",
            model.id(),
            model.display_name(),
            aliases
        );
    }
    println!();
    println!("Render styles (--style <mode>):");
    println!("  ascii        Classic shaded ASCII characters (default)");
    println!("  solid        Clean shaded RGB surface without ASCII or weight digits (--solid)");
    println!("  weights      Neural weight-matrix square tiles 00..99 (--weights)");
    println!();
    println!("Color palettes (--palette <id>):");
    for palette in all_palettes() {
        let aliases = palette.aliases().join(", ");
        println!(
            "  {:<12} {} [aliases: {}]",
            palette.id(),
            palette.display_name(),
            aliases
        );
    }
    println!();
    println!("External meshes:");
    println!(
        "  --obj <file.obj>        Load any Wavefront OBJ (+ .mtl) mesh (or pass <file.obj> directly)"
    );
    println!("  --export-obj <file.obj> Export selected model to Wavefront OBJ + MTL");
    println!();
    println!("Interactive controls:");
    println!("  --fps <1..120>          Target terminal framerate (default: {DEFAULT_TARGET_FPS})");
    println!("  --speed <rad/s>         Turntable rotation speed");
    println!();
    println!("Static exports:");
    println!(
        "  --snapshot <deg> --size <WxH> [--export-png <file.png> | --export-svg <file.svg> | --svg] [--transparent]"
    );
}

/// Runs the interactive 360-degree terminal animation loop using any `FramePresenter`.
fn run_interactive(
    model: &dyn AsciiModel,
    mesh: &Mesh,
    presenter: &dyn FramePresenter,
    cfg: &Config,
) -> io::Result<()> {
    let _guard = TerminalGuard::enter()?;
    let (init_w, init_h) = terminal_size().unwrap_or((160, 56));
    let (mut render_w, mut render_h) = presenter.terminal_grid_dims(init_w, init_h);

    let aspect = presenter.aspect_ratio(false);
    let mut rasterizer = Rasterizer::new(render_w, render_h, mesh.vertices.len(), aspect);
    let mut stdout = io::stdout();

    let tilt_x = cfg.tilt_override.unwrap_or_else(|| model.default_tilt_x());
    let scale = cfg.scale_override.unwrap_or_else(|| model.default_scale());
    let status = format!(
        " {} | Mode: {} @ {} FPS | Ctrl+C to exit",
        model.display_name(),
        presenter.mode_label(),
        cfg.fps
    );

    let mut angle_y = 0.0_f32;
    let mut elapsed_secs = 0.0_f32;
    let frame_budget = Duration::from_secs_f64(1.0 / (cfg.fps as f64));
    let mut last_tick = Instant::now();

    while RUNNING.load(Ordering::SeqCst) {
        let frame_start = Instant::now();
        let dt = (frame_start - last_tick).as_secs_f32().min(0.1);
        last_tick = frame_start;
        elapsed_secs += dt;

        if let Some((tw, th)) = terminal_size() {
            let (new_w, new_h) = presenter.terminal_grid_dims(tw, th);
            if new_w != render_w || new_h != render_h {
                render_w = new_w;
                render_h = new_h;
                rasterizer.resize(render_w, render_h);
                stdout.write_all(b"\x1b[2J\x1b[H")?;
            }
        }

        angle_y = (angle_y + cfg.rotation_speed * dt).rem_euclid(2.0 * PI);

        rasterizer.render_frame(
            model,
            mesh,
            angle_y,
            tilt_x,
            scale,
            elapsed_secs,
            cfg.part_speed,
        );

        let frame = presenter.format_terminal(&mut rasterizer.framebuffer, Some(&status));
        if frame.len() > 16 {
            stdout.write_all(frame.as_bytes())?;
            stdout.flush()?;
        }

        let elapsed = frame_start.elapsed();
        if let Some(remaining) = frame_budget.checked_sub(elapsed) {
            thread::sleep(remaining);
        }
    }

    Ok(())
}

/// Application entry point: resolves the selected 3D model and launches interactive, snapshot, PNG, or SVG rendering.
fn main() -> io::Result<()> {
    let cfg = parse_args();

    if cfg.list_models {
        print_registered_models();
        return Ok(());
    }

    let model: Box<dyn AsciiModel> = if let Some(obj_path) = &cfg.obj_path {
        Box::new(ObjModel::new(obj_path))
    } else if let Some(m) = models::find_model(&cfg.model_name) {
        m
    } else {
        eprintln!(
            "Unknown model '{}'. Use --list to inspect available models.",
            cfg.model_name
        );
        std::process::exit(1);
    };

    let mesh = model.build_mesh();

    if let Some(obj_out) = &cfg.export_obj {
        let out_path = Path::new(obj_out);
        obj::export_mesh_to_obj(model.id(), &mesh, out_path)?;
        let mtl_out = out_path.with_extension("mtl");
        eprintln!(
            "Exported {} ({} vertices, {} triangles) -> {} + {}",
            model.id(),
            mesh.vertices.len(),
            mesh.indices.len(),
            out_path.display(),
            mtl_out.display()
        );
        if cfg.snapshot_deg.is_none()
            && cfg.export_svg.is_none()
            && cfg.export_png.is_none()
            && !cfg.svg_stdout
        {
            return Ok(());
        }
    }

    let presenter = build_presenter(&cfg);
    let is_svg_export = cfg.export_svg.is_some() || cfg.svg_stdout;
    let is_png_export = cfg.export_png.is_some();
    let is_image_export = is_svg_export || is_png_export;

    if cfg.snapshot_deg.is_some() || is_image_export {
        let deg = cfg.snapshot_deg.unwrap_or(24.0);
        let default_size = if is_png_export {
            (640, 640)
        } else {
            presenter.default_snapshot_size(is_svg_export)
        };
        let (w, h) = cfg.snapshot_size.unwrap_or(default_size);
        let tilt_x = cfg.tilt_override.unwrap_or_else(|| model.default_tilt_x());
        let scale = cfg.scale_override.unwrap_or_else(|| model.default_scale());
        let aspect = if is_png_export {
            SolidPresenter.aspect_ratio(true)
        } else {
            presenter.aspect_ratio(is_image_export)
        };

        let mut rasterizer = Rasterizer::new(w, h, mesh.vertices.len(), aspect);
        rasterizer.render_frame(
            model.as_ref(),
            &mesh,
            deg.to_radians(),
            tilt_x,
            scale,
            0.0,
            0.0,
        );

        if let Some(png_path) = &cfg.export_png {
            let rgba = SolidPresenter::format_rgba(&rasterizer.framebuffer, cfg.svg_transparent);
            png::write_rgba_png(Path::new(png_path), w, h, &rgba)?;
            return Ok(());
        }

        if let Some(svg_path) = &cfg.export_svg {
            let svg = presenter.format_svg(&rasterizer.framebuffer, cfg.svg_transparent, true);
            fs::write(svg_path, svg)?;
            return Ok(());
        }

        if cfg.svg_stdout {
            let svg = presenter.format_svg(&rasterizer.framebuffer, cfg.svg_transparent, true);
            let mut stdout = io::stdout();
            stdout.write_all(svg.as_bytes())?;
            stdout.flush()?;
            return Ok(());
        }

        let frame = presenter.format_terminal(&mut rasterizer.framebuffer, None);
        let mut stdout = io::stdout();
        stdout.write_all(frame.as_bytes())?;
        stdout.write_all(b"\n")?;
        stdout.flush()?;
        return Ok(());
    }

    run_interactive(model.as_ref(), &mesh, presenter.as_ref(), &cfg)
}
