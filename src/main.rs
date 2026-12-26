mod math;
mod mesh;
mod model;
mod models;
mod platform;
mod renderer;

use std::env;
use std::f32::consts::PI;
use std::fs;
use std::io::{self, Write};
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant};

use crate::mesh::Mesh;
use crate::model::AsciiModel;
use crate::platform::{terminal_size, TerminalGuard, RUNNING};
use crate::renderer::{RenderStyle, Renderer, WeightPalette};

const DEFAULT_USE_COLOR: bool = true;
const DEFAULT_ROTATION_SPEED: f32 = 0.85;
const DEFAULT_PART_SPEED: f32 = 1.15;
const TARGET_FPS: u64 = 45;

/// Runtime rendering configuration parsed from command-line flags.
struct Config {
    model_name: String,
    list_models: bool,
    style: RenderStyle,
    palette: WeightPalette,
    use_color: bool,
    rotation_speed: f32,
    part_speed: f32,
    scale_override: Option<f32>,
    tilt_override: Option<f32>,
    snapshot_deg: Option<f32>,
    snapshot_size: Option<(usize, usize)>,
    export_svg: Option<String>,
    svg_stdout: bool,
    svg_transparent: bool,
}

/// Parses command-line arguments for model selection, render style, palette, animation speeds, and exports.
fn parse_args() -> Config {
    let mut cfg = Config {
        model_name: String::from("cervantes"),
        list_models: false,
        style: RenderStyle::Ascii,
        palette: WeightPalette::Thermal,
        use_color: DEFAULT_USE_COLOR,
        rotation_speed: DEFAULT_ROTATION_SPEED,
        part_speed: DEFAULT_PART_SPEED,
        scale_override: None,
        tilt_override: None,
        snapshot_deg: None,
        snapshot_size: None,
        export_svg: None,
        svg_stdout: false,
        svg_transparent: false,
    };

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--model" | "-m" => {
                if let Some(name) = args.next() {
                    cfg.model_name = name;
                }
            }
            "--style" | "-s" => {
                if let Some(val) = args.next() {
                    cfg.style = match val.to_ascii_lowercase().as_str() {
                        "weights" | "weight" | "matrix" | "tensor" | "pesos" | "blocks" => {
                            RenderStyle::Weights
                        }
                        _ => RenderStyle::Ascii,
                    };
                }
            }
            "--weights" | "--pesos" | "--matrix" => cfg.style = RenderStyle::Weights,
            "--palette" | "-p" => {
                if let Some(val) = args.next() {
                    if let Some(p) = WeightPalette::from_str(&val) {
                        cfg.palette = p;
                    }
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
                            cfg.snapshot_size = Some((w.clamp(16, 400), h.clamp(12, 240)));
                        }
                    }
                }
            }
            "--export-svg" => {
                if let Some(path) = args.next() {
                    cfg.export_svg = Some(path);
                    cfg.style = RenderStyle::Weights;
                }
            }
            "--svg" => {
                cfg.svg_stdout = true;
                cfg.style = RenderStyle::Weights;
            }
            "--transparent" => cfg.svg_transparent = true,
            _ => {}
        }
    }

    cfg
}

/// Prints all registered 3D models and available rendering styles to stdout.
fn print_registered_models() {
    println!("Available 3D models (--model <id>):");
    for model in models::all_models() {
        let aliases = model.aliases().join(", ");
        println!("  {:<12} {} [aliases: {}]", model.id(), model.display_name(), aliases);
    }
    println!();
    println!("Render styles (--style <mode>):");
    println!("  ascii        Classic shaded ASCII characters (default)");
    println!("  weights      Neural weight-matrix square tiles 00..99 (--palette thermal | cobalt)");
    println!();
    println!("Static exports:");
    println!("  --snapshot <deg> --size <WxH> [--export-svg <file.svg> | --svg] [--transparent]");
}

/// Computes effective framebuffer grid dimensions from terminal dimensions for the active render style.
fn grid_dims_for_terminal(term_w: usize, term_h: usize, style: RenderStyle) -> (usize, usize) {
    let h = term_h.saturating_sub(1).max(10);
    let w = match style {
        RenderStyle::Ascii => term_w.max(20),
        RenderStyle::Weights => (term_w / 2).max(12),
    };
    (w, h)
}

/// Runs the interactive 360-degree terminal animation loop in either ASCII or Weight-Matrix mode.
fn run_interactive(model: &dyn AsciiModel, mesh: &Mesh, cfg: &Config) -> io::Result<()> {
    let _guard = TerminalGuard::enter()?;
    let (init_w, init_h) = terminal_size().unwrap_or((160, 56));
    let (mut render_w, mut render_h) = grid_dims_for_terminal(init_w, init_h, cfg.style);

    let aspect = Renderer::aspect_for(cfg.style, false);
    let mut renderer = Renderer::new(render_w, render_h, mesh.vertices.len(), aspect);
    let mut stdout = io::stdout();

    let tilt_x = cfg.tilt_override.unwrap_or_else(|| model.default_tilt_x());
    let scale = cfg.scale_override.unwrap_or_else(|| model.default_scale());

    let mut angle_y = 0.0_f32;
    let mut elapsed_secs = 0.0_f32;
    let frame_budget = Duration::from_millis(1000 / TARGET_FPS);
    let mut last_tick = Instant::now();

    while RUNNING.load(Ordering::SeqCst) {
        let frame_start = Instant::now();
        let dt = (frame_start - last_tick).as_secs_f32().min(0.1);
        last_tick = frame_start;
        elapsed_secs += dt;

        if let Some((tw, th)) = terminal_size() {
            let (new_w, new_h) = grid_dims_for_terminal(tw, th, cfg.style);
            if new_w != render_w || new_h != render_h {
                render_w = new_w;
                render_h = new_h;
                renderer.resize(render_w, render_h);
                stdout.write_all(b"\x1b[2J\x1b[H")?;
            }
        }

        angle_y = (angle_y + cfg.rotation_speed * dt).rem_euclid(2.0 * PI);

        renderer.render_frame(
            model,
            mesh,
            angle_y,
            tilt_x,
            scale,
            elapsed_secs,
            cfg.part_speed,
        );

        let mode_label = match (cfg.style, cfg.palette, cfg.use_color) {
            (RenderStyle::Ascii, _, true) => "ASCII TrueColor",
            (RenderStyle::Ascii, _, false) => "Pure ASCII",
            (RenderStyle::Weights, WeightPalette::Thermal, true) => "Weights Thermal",
            (RenderStyle::Weights, WeightPalette::Cobalt, true) => "Weights Cobalt",
            (RenderStyle::Weights, _, false) => "Weights Mono",
        };
        let status = format!(
            " {} | Mode: {} | Ctrl+C to exit",
            model.display_name(),
            mode_label
        );
        let frame = match cfg.style {
            RenderStyle::Ascii => renderer.format_ascii_frame(cfg.use_color, Some(&status)),
            RenderStyle::Weights => {
                renderer.format_weights_frame(cfg.palette, cfg.use_color, Some(&status))
            }
        };
        stdout.write_all(frame.as_bytes())?;
        stdout.flush()?;

        let elapsed = frame_start.elapsed();
        if elapsed < frame_budget {
            thread::sleep(frame_budget - elapsed);
        }
    }

    Ok(())
}

/// Application entry point: resolves the selected 3D model and launches interactive, snapshot, or SVG rendering.
fn main() -> io::Result<()> {
    let cfg = parse_args();

    if cfg.list_models {
        print_registered_models();
        return Ok(());
    }

    let model = match models::find_model(&cfg.model_name) {
        Some(m) => m,
        None => {
            eprintln!("Unknown model '{}'. Use --list to inspect available models.", cfg.model_name);
            std::process::exit(1);
        }
    };

    let mesh = model.build_mesh();

    let is_svg_export = cfg.export_svg.is_some() || cfg.svg_stdout;
    if cfg.snapshot_deg.is_some() || is_svg_export {
        let deg = cfg.snapshot_deg.unwrap_or(24.0);
        let default_size = match cfg.style {
            RenderStyle::Ascii => (140, 56),
            RenderStyle::Weights => (96, 96),
        };
        let (w, h) = cfg.snapshot_size.unwrap_or(default_size);
        let tilt_x = cfg.tilt_override.unwrap_or_else(|| model.default_tilt_x());
        let scale = cfg.scale_override.unwrap_or_else(|| model.default_scale());
        let aspect = Renderer::aspect_for(cfg.style, is_svg_export);

        let mut renderer = Renderer::new(w, h, mesh.vertices.len(), aspect);
        renderer.render_frame(model.as_ref(), &mesh, deg.to_radians(), tilt_x, scale, 0.0, 0.0);

        if let Some(svg_path) = &cfg.export_svg {
            let svg = renderer.format_weights_svg(cfg.palette, cfg.svg_transparent, true);
            fs::write(svg_path, svg)?;
            return Ok(());
        }

        if cfg.svg_stdout {
            let svg = renderer.format_weights_svg(cfg.palette, cfg.svg_transparent, true);
            let mut stdout = io::stdout();
            stdout.write_all(svg.as_bytes())?;
            stdout.flush()?;
            return Ok(());
        }

        let frame = match cfg.style {
            RenderStyle::Ascii => renderer.format_ascii_frame(cfg.use_color, None),
            RenderStyle::Weights => renderer.format_weights_frame(cfg.palette, cfg.use_color, None),
        };
        let mut stdout = io::stdout();
        stdout.write_all(frame.as_bytes())?;
        stdout.write_all(b"\n")?;
        stdout.flush()?;
        return Ok(());
    }

    run_interactive(model.as_ref(), &mesh, &cfg)
}
