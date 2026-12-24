//! Workspace automation & visual E2E regression runner (`cargo xtask ...`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use serde_json::Value;

const PIXEL_CHANNEL_TOLERANCE: u8 = 16;

struct SceneSpec {
    name: &'static str,
    scene: &'static str,
    size: &'static str,
    description: &'static str,
    showcase_file: Option<&'static str>,
}

struct ScriptSpec {
    name: &'static str,
    script: &'static str,
    size: &'static str,
    description: &'static str,
    expected_text: &'static str,
    showcase_strip: Option<&'static str>,
}

const SCENE_SPECS: &[SceneSpec] = &[
    SceneSpec {
        name: "default",
        scene: "default",
        size: "440x700",
        description: "Obsidian dark theme, standard keypad idle state",
        showcase_file: Some("default.png"),
    },
    SceneSpec {
        name: "expression",
        scene: "expression",
        size: "440x700",
        description: "Live expression preview with active operator ring",
        showcase_file: Some("expression.png"),
    },
    SceneSpec {
        name: "scientific",
        scene: "scientific",
        size: "580x700",
        description: "Scientific mode with DEG unit, memory badge, trig + pi",
        showcase_file: Some("scientific.png"),
    },
    SceneSpec {
        name: "history",
        scene: "history",
        size: "440x770",
        description: "Expanded scrollable history tape drawer",
        showcase_file: Some("history.png"),
    },
    SceneSpec {
        name: "light",
        scene: "light",
        size: "440x700",
        description: "Porcelain light studio theme",
        showcase_file: Some("light.png"),
    },
    SceneSpec {
        name: "braun",
        scene: "braun",
        size: "580x700",
        description: "Dieter Rams Braun ET66 homage in scientific mode",
        showcase_file: Some("braun.png"),
    },
];

const SCRIPT_SPECS: &[ScriptSpec] = &[
    ScriptSpec {
        name: "e2e_arithmetic_flow",
        script: "tests/e2e/scripts/arithmetic_flow.json",
        size: "440x700",
        description: "Scripted pointer journey: 42 x 1.5 = 63 with filmstrip",
        expected_text: "63",
        showcase_strip: Some("arithmetic_flow_strip.png"),
    },
    ScriptSpec {
        name: "e2e_scientific_braun_tour",
        script: "tests/e2e/scripts/scientific_braun_tour.json",
        size: "580x770",
        description: "Scripted journey: Scientific -> sin(30) = 0.5 -> M+ -> Braun -> History",
        expected_text: "0.5",
        showcase_strip: Some("scientific_braun_strip.png"),
    },
];

struct ReportItem {
    name: String,
    description: String,
    kind: &'static str,
    passed: bool,
    diff_pct: f64,
    elements: usize,
    notes: String,
    has_strip: bool,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("visual") => run_visual(&args[1..]),
        Some("check-all") => run_check_all(),
        _ => {
            eprintln!("Usage:");
            eprintln!("  cargo xtask visual [--bless | --verify] [--max-diff-pct <f64>]");
            eprintln!("  cargo xtask check-all");
            ExitCode::FAILURE
        }
    }
}

fn run_check_all() -> ExitCode {
    let steps: &[(&str, &[&str])] = &[
        ("cargo", &["fmt", "--check"]),
        (
            "cargo",
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
        ),
        ("rune", &["check", "--pins-only"]),
        ("cargo", &["test", "--workspace"]),
    ];
    for &(cmd, cmd_args) in steps {
        println!(":: Running `{cmd} {}`", cmd_args.join(" "));
        let status = Command::new(cmd)
            .args(cmd_args)
            .status()
            .expect("failed to launch command");
        if !status.success() {
            eprintln!("FAIL: `{cmd} {}` exited with {status}", cmd_args.join(" "));
            return ExitCode::FAILURE;
        }
    }
    run_visual(&["--verify".to_owned()])
}

fn run_visual(args: &[String]) -> ExitCode {
    let bless = args.iter().any(|a| a == "--bless");
    let mut max_diff_pct = 1.0_f64;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--max-diff-pct"
            && let Some(val) = args.get(i + 1)
        {
            max_diff_pct = val.parse::<f64>().unwrap_or(1.0);
            i += 1;
        }
        i += 1;
    }

    println!(":: Building rune-calc with --features tooling");
    let build_status = Command::new("cargo")
        .args(["build", "--bin", "rune-calc", "--features", "tooling"])
        .status()
        .expect("failed to run cargo build");
    if !build_status.success() {
        return ExitCode::FAILURE;
    }

    let bin = find_binary("rune-calc");
    let golden_dir = Path::new("tests/visual/golden");
    let showcase_dir = Path::new("docs/screenshots");
    let report_dir = Path::new("target/visual-report");
    let images_dir = report_dir.join("images");
    let tree_dir = report_dir.join("trees");

    fs::create_dir_all(golden_dir).expect("create golden dir");
    fs::create_dir_all(showcase_dir).expect("create showcase dir");
    fs::create_dir_all(&images_dir).expect("create images dir");
    fs::create_dir_all(&tree_dir).expect("create tree dir");

    let mut items = Vec::new();
    let mut any_failed = false;

    for spec in SCENE_SPECS {
        let actual_png = images_dir.join(format!("{}.actual.png", spec.name));
        let tree_json = tree_dir.join(format!("{}.json", spec.name));
        println!(":: Capturing scene `{}` ({})", spec.name, spec.size);
        let status = Command::new(&bin)
            .args([
                "--scene",
                spec.scene,
                "--size",
                spec.size,
                "--scale",
                "2",
                "--settle",
                "--snap",
                actual_png.to_str().unwrap(),
                "--tree",
                tree_json.to_str().unwrap(),
            ])
            .status()
            .expect("failed to execute rune-calc");
        if !status.success() {
            eprintln!("FAIL: scene `{}` exited with {status}", spec.name);
            any_failed = true;
            continue;
        }

        let (elements, tree_notes) = inspect_tree(&tree_json, None);
        if bless {
            let golden_path = golden_dir.join(format!("{}.png", spec.name));
            fs::copy(&actual_png, &golden_path).expect("copy golden png");
            if let Some(showcase) = spec.showcase_file {
                fs::copy(&actual_png, showcase_dir.join(showcase)).expect("copy showcase png");
            }
            items.push(ReportItem {
                name: spec.name.to_owned(),
                description: spec.description.to_owned(),
                kind: "Scene",
                passed: true,
                diff_pct: 0.0,
                elements,
                notes: format!("Blessed baseline. {tree_notes}"),
                has_strip: false,
            });
        } else {
            let (passed, diff_pct, diff_note) = compare_with_golden(
                spec.name,
                &actual_png,
                &golden_dir.join(format!("{}.png", spec.name)),
                &images_dir,
                max_diff_pct,
            );
            if !passed {
                any_failed = true;
            }
            items.push(ReportItem {
                name: spec.name.to_owned(),
                description: spec.description.to_owned(),
                kind: "Scene",
                passed,
                diff_pct,
                elements,
                notes: format!("{diff_note} {tree_notes}"),
                has_strip: false,
            });
        }
    }

    for spec in SCRIPT_SPECS {
        let actual_png = images_dir.join(format!("{}.actual.png", spec.name));
        let strip_png = images_dir.join(format!("{}.strip.png", spec.name));
        let tree_json = tree_dir.join(format!("{}.json", spec.name));
        println!(":: Replaying E2E script `{}`", spec.name);
        let status = Command::new(&bin)
            .args([
                "--script",
                spec.script,
                "--size",
                spec.size,
                "--scale",
                "2",
                "--frames",
                "60",
                "--every",
                "10",
                "--cols",
                "6",
                "--settle",
                "--snap",
                actual_png.to_str().unwrap(),
                "--strip",
                strip_png.to_str().unwrap(),
                "--tree",
                tree_json.to_str().unwrap(),
            ])
            .status()
            .expect("failed to execute scripted e2e");
        if !status.success() {
            eprintln!("FAIL: script `{}` exited with {status}", spec.name);
            any_failed = true;
            continue;
        }

        let (elements, tree_notes) = inspect_tree(&tree_json, Some(spec.expected_text));
        let tree_ok = !tree_notes.starts_with("MISSING");
        if bless {
            let golden_path = golden_dir.join(format!("{}.png", spec.name));
            fs::copy(&actual_png, &golden_path).expect("copy script golden png");
            if let Some(showcase_strip) = spec.showcase_strip {
                fs::copy(&strip_png, showcase_dir.join(showcase_strip))
                    .expect("copy showcase strip");
            }
            if !tree_ok {
                any_failed = true;
            }
            items.push(ReportItem {
                name: spec.name.to_owned(),
                description: spec.description.to_owned(),
                kind: "E2E Script",
                passed: tree_ok,
                diff_pct: 0.0,
                elements,
                notes: format!("Blessed baseline. {tree_notes}"),
                has_strip: strip_png.exists(),
            });
        } else {
            let (vis_ok, diff_pct, diff_note) = compare_with_golden(
                spec.name,
                &actual_png,
                &golden_dir.join(format!("{}.png", spec.name)),
                &images_dir,
                max_diff_pct,
            );
            let passed = vis_ok && tree_ok;
            if !passed {
                any_failed = true;
            }
            items.push(ReportItem {
                name: spec.name.to_owned(),
                description: spec.description.to_owned(),
                kind: "E2E Script",
                passed,
                diff_pct,
                elements,
                notes: format!("{diff_note} {tree_notes}"),
                has_strip: strip_png.exists(),
            });
        }
    }

    write_html_report(report_dir, &items, bless, max_diff_pct);
    write_markdown_summary(report_dir, &items, bless, max_diff_pct);

    println!(
        ":: Visual report generated at {}/index.html",
        report_dir.display()
    );
    if any_failed {
        eprintln!("FAIL: one or more visual/E2E checks failed");
        ExitCode::FAILURE
    } else {
        println!(":: All {} visual/E2E checks passed!", items.len());
        ExitCode::SUCCESS
    }
}

fn find_binary(name: &str) -> PathBuf {
    let exe = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_owned()
    };
    Path::new("target/debug").join(exe)
}

fn inspect_tree(path: &Path, expected_text: Option<&str>) -> (usize, String) {
    let Ok(raw) = fs::read_to_string(path) else {
        return (0, "tree unreadable".to_owned());
    };
    let Ok(val) = serde_json::from_str::<Value>(&raw) else {
        return (0, "tree invalid JSON".to_owned());
    };
    let elements = val
        .get("elements")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    expected_text.map_or_else(
        || (elements, format!("{elements} elements laid out.")),
        |expected| {
            let found = raw.contains(expected);
            if found {
                (elements, format!("Verified text `{expected}` in tree."))
            } else {
                (
                    elements,
                    format!("MISSING expected text `{expected}` in tree!"),
                )
            }
        },
    )
}

fn decode_png(path: &Path) -> Result<(u32, u32, Vec<u8>), String> {
    let file = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder
        .read_info()
        .map_err(|e| format!("decode info {}: {e}", path.display()))?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| format!("decode frame {}: image too large", path.display()))?;
    let mut buf = vec![0; size];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("decode frame {}: {e}", path.display()))?;
    let bytes = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => bytes.to_vec(),
        png::ColorType::Rgb => bytes
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => bytes
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|c| [c[0], c[0], c[0], c[1]])
            .collect(),
        png::ColorType::Grayscale => bytes.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return Err("unexpected indexed PNG".to_owned()),
    };
    Ok((info.width, info.height, rgba))
}

fn write_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    let file = File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
    let w = BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("header {}: {e}", path.display()))?;
    writer
        .write_image_data(rgba)
        .map_err(|e| format!("write data {}: {e}", path.display()))
}

fn compare_with_golden(
    name: &str,
    actual_path: &Path,
    golden_path: &Path,
    images_dir: &Path,
    max_diff_pct: f64,
) -> (bool, f64, String) {
    if !golden_path.exists() {
        return (
            false,
            100.0,
            "Golden baseline missing (run `cargo xtask visual --bless`).".to_owned(),
        );
    }
    let expected_copy = images_dir.join(format!("{name}.expected.png"));
    let _ = fs::copy(golden_path, &expected_copy);

    let (ew, eh, er) = match decode_png(golden_path) {
        Ok(v) => v,
        Err(e) => return (false, 100.0, e),
    };
    let (aw, ah, ar) = match decode_png(actual_path) {
        Ok(v) => v,
        Err(e) => return (false, 100.0, e),
    };
    if ew != aw || eh != ah {
        return (
            false,
            100.0,
            format!("Dimension mismatch: expected {ew}x{eh}, got {aw}x{ah}."),
        );
    }

    let total_pixels = (ew as usize) * (eh as usize);
    let mut diff_pixels = 0usize;
    let mut diff_rgba = Vec::with_capacity(ar.len());
    for (ep, ap) in er
        .as_chunks::<4>()
        .0
        .iter()
        .zip(ar.as_chunks::<4>().0.iter())
    {
        let dr = ep[0].abs_diff(ap[0]);
        let dg = ep[1].abs_diff(ap[1]);
        let db = ep[2].abs_diff(ap[2]);
        let da = ep[3].abs_diff(ap[3]);
        let max_d = dr.max(dg).max(db).max(da);
        if max_d > PIXEL_CHANNEL_TOLERANCE {
            diff_pixels += 1;
            diff_rgba.extend_from_slice(&[255, 0, 140, 255]);
        } else {
            let luma = (u16::from(ap[0]) + u16::from(ap[1]) + u16::from(ap[2])) / 9;
            let dim = luma as u8;
            diff_rgba.extend_from_slice(&[dim, dim, dim, 255]);
        }
    }

    let diff_pct = if total_pixels == 0 {
        0.0
    } else {
        (diff_pixels as f64 / total_pixels as f64) * 100.0
    };
    let diff_path = images_dir.join(format!("{name}.diff.png"));
    let _ = write_png(&diff_path, ew, eh, &diff_rgba);

    let passed = diff_pct <= max_diff_pct;
    let note = if passed {
        format!("Diff {diff_pct:.2}% (<= {max_diff_pct:.2}%).")
    } else {
        format!("EXCEEDED diff {diff_pct:.2}% (> {max_diff_pct:.2}%).")
    };
    (passed, diff_pct, note)
}

fn write_markdown_summary(dir: &Path, items: &[ReportItem], bless: bool, max_diff_pct: f64) {
    let passed = items.iter().filter(|i| i.passed).count();
    let total = items.len();
    let mode = if bless { "BLESS" } else { "VERIFY" };
    let mut md = String::new();
    let _ = writeln!(md, "## Visual E2E Report ({mode})");
    let _ = writeln!(
        md,
        "\n**{passed}/{total} checks passed** (max diff tolerance: `{max_diff_pct:.2}%`, channel tolerance: `{PIXEL_CHANNEL_TOLERANCE}`)\n"
    );
    let _ = writeln!(md, "| Status | Type | Scenario | Diff | Elements | Notes |");
    let _ = writeln!(md, "| :---: | --- | --- | ---: | ---: | --- |");
    for item in items {
        let icon = if item.passed { "✅" } else { "❌" };
        let _ = writeln!(
            md,
            "| {icon} | {} | `{}` | {:.2}% | {} | {} |",
            item.kind, item.name, item.diff_pct, item.elements, item.notes
        );
    }
    fs::write(dir.join("summary.md"), md).expect("write summary.md");
}

fn write_html_report(dir: &Path, items: &[ReportItem], bless: bool, max_diff_pct: f64) {
    let passed = items.iter().filter(|i| i.passed).count();
    let total = items.len();
    let mode = if bless { "BLESS" } else { "VERIFY" };

    let mut cards = String::new();
    for item in items {
        let badge_cls = if item.passed { "pass" } else { "fail" };
        let badge_txt = if item.passed { "PASS" } else { "FAIL" };
        let img_row = if bless {
            format!(
                r#"<figure><figcaption>Captured</figcaption><img src="images/{0}.actual.png" alt="{0}"></figure>"#,
                item.name
            )
        } else {
            format!(
                r#"<figure><figcaption>Expected</figcaption><img src="images/{0}.expected.png" alt="{0} expected"></figure>
                   <figure><figcaption>Actual</figcaption><img src="images/{0}.actual.png" alt="{0} actual"></figure>
                   <figure><figcaption>Diff</figcaption><img src="images/{0}.diff.png" alt="{0} diff"></figure>"#,
                item.name
            )
        };
        let strip_html = if item.has_strip {
            format!(
                r#"<div class="strip"><h4>Animation Filmstrip</h4><img src="images/{0}.strip.png" alt="{0} strip"></div>"#,
                item.name
            )
        } else {
            String::new()
        };
        let _ = write!(
            cards,
            r#"<section class="card {badge_cls}">
  <div class="card-head">
    <div>
      <span class="kind">{}</span>
      <h3>{}</h3>
      <p class="desc">{}</p>
    </div>
    <div class="metrics">
      <span class="badge {badge_cls}">{badge_txt}</span>
      <span class="metric">Diff: {:.2}%</span>
      <span class="metric">Elements: {}</span>
    </div>
  </div>
  <p class="notes">{}</p>
  <div class="grid">{img_row}</div>
  {strip_html}
</section>
"#,
            item.kind, item.name, item.description, item.diff_pct, item.elements, item.notes
        );
    }

    let html = format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>rune-calc Visual E2E Report</title>
<style>
  :root {{ color-scheme: dark; }}
  body {{ margin: 0; font-family: system-ui, -apple-system, sans-serif; background: #0f1117; color: #e6e9f0; padding: 28px; }}
  header {{ display: flex; justify-content: space-between; align-items: baseline; border-bottom: 1px solid #262b38; padding-bottom: 16px; margin-bottom: 24px; }}
  h1 {{ margin: 0; font-size: 24px; }}
  .summary {{ font-size: 14px; color: #9aa4b8; }}
  .card {{ background: #171a23; border: 1px solid #272c3a; border-radius: 14px; padding: 18px; margin-bottom: 20px; }}
  .card.fail {{ border-color: #ef4444; }}
  .card-head {{ display: flex; justify-content: space-between; gap: 16px; align-items: flex-start; }}
  .kind {{ font-size: 11px; text-transform: uppercase; letter-spacing: 0.08em; color: #f59e0b; }}
  h3 {{ margin: 4px 0; font-size: 18px; }}
  .desc, .notes {{ margin: 4px 0; color: #9aa4b8; font-size: 13px; }}
  .metrics {{ display: flex; gap: 10px; align-items: center; }}
  .metric {{ font-size: 12px; color: #cbd5e1; background: #222736; padding: 4px 10px; border-radius: 8px; }}
  .badge {{ font-size: 11px; font-weight: 700; padding: 4px 10px; border-radius: 8px; }}
  .badge.pass {{ background: #064e3b; color: #6ee7b7; }}
  .badge.fail {{ background: #7f1d1d; color: #fca5a5; }}
  .grid {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 12px; margin-top: 14px; }}
  figure {{ margin: 0; background: #0c0e14; padding: 8px; border-radius: 10px; border: 1px solid #242938; }}
  figcaption {{ font-size: 11px; color: #9aa4b8; margin-bottom: 6px; }}
  img {{ width: 100%; border-radius: 6px; display: block; }}
  .strip {{ margin-top: 14px; }}
  .strip h4 {{ margin: 0 0 8px 0; font-size: 12px; color: #9aa4b8; }}
</style>
</head>
<body>
  <header>
    <h1>rune-calc Visual E2E Report ({mode})</h1>
    <div class="summary">{passed}/{total} passed &middot; max diff {max_diff_pct:.2}% &middot; channel tol {PIXEL_CHANNEL_TOLERANCE}</div>
  </header>
  {cards}
</body>
</html>
"#
    );
    fs::write(dir.join("index.html"), html).expect("write index.html");
}
