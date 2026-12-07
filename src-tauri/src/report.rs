use std::fs;
use std::io::Write;
use std::path::PathBuf;

use flate2::write::ZlibEncoder;
use flate2::Compression;
use image::ImageReader;

use crate::error::{AppError, AppResult};
use crate::model::{DiagnosticRun, DiagnosticStrategyResult, SystemInfo};

const REPO_URL: &str = "https://github.com/krwg/zapp";
const LOGO_PNG: &[u8] = include_bytes!("../assets/shield-64.png");

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReportFormat {
    Md,
    Txt,
    Pdf,
}

pub fn export_diagnostics_report(
    run: &DiagnosticRun,
    system: &SystemInfo,
    format: ReportFormat,
) -> AppResult<PathBuf> {
    let stamp = run
        .finished_at
        .as_deref()
        .or(run.started_at.as_deref())
        .unwrap_or("report")
        .replace(':', "-");
    let (ext, filter_name, bytes) = match format {
        ReportFormat::Md => (
            "md",
            "Markdown",
            build_markdown(run, system).into_bytes(),
        ),
        ReportFormat::Txt => ("txt", "Text", build_text(run, system).into_bytes()),
        ReportFormat::Pdf => ("pdf", "PDF", build_pdf(run, system)?),
    };

    let path = rfd::FileDialog::new()
        .set_title("Save smart-check report")
        .set_file_name(format!("zapp-smart-check-{stamp}.{ext}"))
        .add_filter(filter_name, &[ext])
        .save_file()
        .ok_or_else(|| AppError::from("Save cancelled"))?;

    fs::write(&path, bytes).map_err(|e| AppError::from(e.to_string()))?;
    Ok(path)
}

fn header_lines(run: &DiagnosticRun, system: &SystemInfo) -> Vec<String> {
    vec![
        "zapp - smart check report".into(),
        format!("app {} | engine {}", system.app_version, system.engine_version),
        format!("repo {REPO_URL}"),
        format!(
            "started {} | finished {}",
            run.started_at.as_deref().unwrap_or("-"),
            run.finished_at.as_deref().unwrap_or("-")
        ),
        format!(
            "working {} / {} | mode {:?}",
            run.working_count,
            run.results.len(),
            run.phase
        ),
        String::new(),
    ]
}

fn ranked_results(run: &DiagnosticRun) -> Vec<&DiagnosticStrategyResult> {
    let mut ranked: Vec<&DiagnosticStrategyResult> = run.results.iter().collect();
    ranked.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then(b.soft_score.cmp(&a.soft_score))
            .then(a.latency_ms.unwrap_or(u32::MAX).cmp(&b.latency_ms.unwrap_or(u32::MAX)))
    });
    ranked
}

pub fn build_markdown(run: &DiagnosticRun, system: &SystemInfo) -> String {
    let mut out = String::new();
    out.push_str("# zapp - smart check report\n\n");
    out.push_str(&format!(
        "- **App:** {}\n- **Engine:** {}\n- **Repo:** {}\n- **Started:** {}\n- **Finished:** {}\n- **Working:** {} / {}\n\n",
        system.app_version,
        system.engine_version,
        REPO_URL,
        run.started_at.as_deref().unwrap_or("-"),
        run.finished_at.as_deref().unwrap_or("-"),
        run.working_count,
        run.results.len()
    ));
    out.push_str("## Ranking\n\n");
    for (i, row) in ranked_results(run).into_iter().enumerate() {
        out.push_str(&format!(
            "### #{}. {} - score {} | soft {} | {} ms | {}\n\n",
            i + 1,
            row.name,
            row.score,
            row.soft_score,
            row.latency_ms.unwrap_or(0),
            if row.success { "PASS" } else { "FAIL" }
        ));
        if !row.notes.is_empty() {
            out.push_str(&format!("- Analysis: {}\n", row.notes));
        }
        for s in &row.services {
            out.push_str(&format!(
                "- Service `{}`: {} {}\n",
                s.service,
                s.score,
                if s.ok { "ok" } else { "weak" }
            ));
        }
        for h in &row.hosts {
            out.push_str(&format!(
                "  - `{}` [{}] {} | {}\n",
                h.host,
                if h.critical { "critical" } else { "soft" },
                if h.ok { "ok" } else { "fail" },
                h.note
            ));
        }
        out.push('\n');
    }
    out
}

pub fn build_text(run: &DiagnosticRun, system: &SystemInfo) -> String {
    let mut out = String::new();
    for line in header_lines(run, system) {
        out.push_str(&line);
        out.push('\n');
    }
    for (i, row) in ranked_results(run).into_iter().enumerate() {
        out.push_str(&format!(
            "#{}. {} | score={} soft={} lat={}ms | {}\n",
            i + 1,
            row.name,
            row.score,
            row.soft_score,
            row.latency_ms.unwrap_or(0),
            if row.success { "PASS" } else { "FAIL" }
        ));
        if !row.notes.is_empty() {
            out.push_str(&format!("   {}\n", row.notes));
        }
        for h in &row.hosts {
            out.push_str(&format!(
                "   - {} ({}) {} | {}\n",
                h.host,
                if h.critical { "crit" } else { "soft" },
                if h.ok { "ok" } else { "fail" },
                h.note
            ));
        }
        out.push('\n');
    }
    out
}

/// Helvetica/WinAnsi only — strip anything outside printable ASCII.
fn pdf_ascii(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '·' | '•' => out.push('|'),
            '—' | '–' | '−' => out.push('-'),
            '…' => out.push_str("..."),
            '“' | '”' | '„' | '«' | '»' => out.push('"'),
            '‘' | '’' => out.push('\''),
            '×' => out.push('x'),
            c if c.is_ascii() && (c == ' ' || c == '\t' || !c.is_control()) => out.push(c),
            _ => out.push('?'),
        }
    }
    out
}

fn pdf_escape(s: &str) -> String {
    pdf_ascii(s)
        .replace('\\', "\\\\")
        .replace('(', "[")
        .replace(')', "]")
}

fn truncate(s: &str, max: usize) -> String {
    let t = pdf_ascii(s).replace('\n', " ");
    if t.chars().count() <= max {
        t
    } else {
        format!(
            "{}...",
            t.chars().take(max.saturating_sub(3)).collect::<String>()
        )
    }
}

struct LogoImage {
    width: u32,
    height: u32,
    rgb: Vec<u8>,
}

fn load_logo() -> AppResult<LogoImage> {
    let reader = ImageReader::new(std::io::Cursor::new(LOGO_PNG))
        .with_guessed_format()
        .map_err(|e| AppError::from(e.to_string()))?;
    let img = reader
        .decode()
        .map_err(|e| AppError::from(e.to_string()))?
        .into_rgba8();
    let (width, height) = img.dimensions();
    let mut rgb = Vec::with_capacity((width * height * 3) as usize);
    for px in img.pixels() {
        let a = px[3] as f32 / 255.0;
        let r = (px[0] as f32 * a).round() as u8;
        let g = (px[1] as f32 * a).round() as u8;
        let b = (px[2] as f32 * a).round() as u8;
        rgb.push(r);
        rgb.push(g);
        rgb.push(b);
    }
    Ok(LogoImage { width, height, rgb })
}

fn zlib_bytes(raw: &[u8]) -> AppResult<Vec<u8>> {
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::fast());
    enc.write_all(raw)
        .map_err(|e| AppError::from(e.to_string()))?;
    enc.finish().map_err(|e| AppError::from(e.to_string()))
}

pub fn build_pdf(run: &DiagnosticRun, system: &SystemInfo) -> AppResult<Vec<u8>> {
    let logo = load_logo()?;
    let logo_flate = zlib_bytes(&logo.rgb)?;

    let ranked = ranked_results(run);
    let mut body_lines: Vec<(bool, String)> = Vec::new();

    body_lines.push((
        false,
        format!(
            "app {}  |  engine {}  |  working {} / {}",
            system.app_version,
            system.engine_version,
            run.working_count,
            run.results.len()
        ),
    ));
    body_lines.push((false, format!("repo {REPO_URL}")));
    body_lines.push((
        false,
        format!(
            "started {}   finished {}",
            run.started_at.as_deref().unwrap_or("-"),
            run.finished_at.as_deref().unwrap_or("-")
        ),
    ));
    body_lines.push((false, String::new()));
    body_lines.push((true, "RESULTS".into()));
    body_lines.push((false, String::new()));

    for (i, row) in ranked.iter().enumerate() {
        body_lines.push((
            true,
            format!(
                "#{}. {}   {}   score {} | soft {} | {} ms",
                i + 1,
                row.name,
                if row.success { "PASS" } else { "FAIL" },
                row.score,
                row.soft_score,
                row.latency_ms.unwrap_or(0)
            ),
        ));
        if !row.notes.is_empty() {
            body_lines.push((false, format!("    {}", truncate(&row.notes, 96))));
        }
        for h in row.hosts.iter().take(10) {
            body_lines.push((
                false,
                format!(
                    "    {}  {}  [{}]  {}",
                    if h.ok { "+" } else { "x" },
                    h.host,
                    if h.critical { "crit" } else { "soft" },
                    truncate(&h.note, 52)
                ),
            ));
        }
        body_lines.push((false, String::new()));
    }

    const LINES_PER_PAGE: usize = 42;
    let mut pages: Vec<Vec<(bool, String)>> = Vec::new();
    let mut page: Vec<(bool, String)> = Vec::new();
    for line in body_lines {
        page.push(line);
        if page.len() >= LINES_PER_PAGE {
            pages.push(std::mem::take(&mut page));
        }
    }
    if !page.is_empty() {
        pages.push(page);
    }
    if pages.is_empty() {
        pages.push(vec![(false, "(empty report)".into())]);
    }

    let page_count = pages.len();
    let content_objs: Vec<String> = pages
        .iter()
        .enumerate()
        .map(|(idx, lines)| pdf_page_stream(lines, idx + 1, page_count))
        .collect();

    // Objects: 1 Catalog, 2 Pages, 3 F1, 4 F2, 5 Image, then contents, then pages
    let font_reg = 3usize;
    let font_bold = 4usize;
    let image_id = 5usize;
    let content_start = 6usize;
    let page_start = content_start + content_objs.len();

    let mut pdf: Vec<u8> = Vec::new();
    writeln!(pdf, "%PDF-1.4").ok();
    let mut offsets: Vec<usize> = Vec::new();

    let mut write_obj = |pdf: &mut Vec<u8>, offsets: &mut Vec<usize>, id: usize, body: &[u8]| {
        offsets.push(pdf.len());
        let _ = write!(pdf, "{id} 0 obj\n");
        let _ = pdf.write_all(body);
        let _ = write!(pdf, "\nendobj\n");
    };

    let pages_kids: String = (0..content_objs.len())
        .map(|i| format!("{} 0 R", page_start + i))
        .collect::<Vec<_>>()
        .join(" ");

    write_obj(
        &mut pdf,
        &mut offsets,
        1,
        b"<< /Type /Catalog /Pages 2 0 R >>",
    );
    write_obj(
        &mut pdf,
        &mut offsets,
        2,
        format!(
            "<< /Type /Pages /Count {} /Kids [{}] >>",
            content_objs.len(),
            pages_kids
        )
        .as_bytes(),
    );
    write_obj(
        &mut pdf,
        &mut offsets,
        font_reg,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
    );
    write_obj(
        &mut pdf,
        &mut offsets,
        font_bold,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>",
    );

    let mut img_body = Vec::new();
    let _ = write!(
        img_body,
        "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",
        logo.width,
        logo.height,
        logo_flate.len()
    );
    img_body.extend_from_slice(&logo_flate);
    img_body.extend_from_slice(b"\nendstream");
    write_obj(&mut pdf, &mut offsets, image_id, &img_body);

    for (i, stream) in content_objs.iter().enumerate() {
        let id = content_start + i;
        let mut body = Vec::new();
        let _ = write!(
            body,
            "<< /Length {} >>\nstream\n{}\nendstream",
            stream.as_bytes().len(),
            stream
        );
        write_obj(&mut pdf, &mut offsets, id, &body);
    }

    for i in 0..content_objs.len() {
        let id = page_start + i;
        let content_id = content_start + i;
        let body = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] \
             /Resources << /Font << /F1 {font_reg} 0 R /F2 {font_bold} 0 R >> \
             /XObject << /Im1 {image_id} 0 R >> >> \
             /Contents {content_id} 0 R >>"
        );
        write_obj(&mut pdf, &mut offsets, id, body.as_bytes());
    }

    let xref_at = pdf.len();
    let obj_count = page_start + content_objs.len();
    let _ = writeln!(pdf, "xref");
    let _ = writeln!(pdf, "0 {obj_count}");
    let _ = writeln!(pdf, "0000000000 65535 f ");
    for off in &offsets {
        let _ = writeln!(pdf, "{off:010} 00000 n ");
    }
    let _ = write!(
        pdf,
        "trailer\n<< /Size {obj_count} /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n"
    );
    Ok(pdf)
}

pub fn sample_diagnostics_run() -> (DiagnosticRun, SystemInfo) {
    use crate::model::{
        AvailabilityStatus, DiagnosticHostDetail, DiagnosticPhase, DiagnosticServiceScore,
        PathVerdict,
    };

    let system = SystemInfo {
        app_version: "0.2.8".into(),
        engine_version: "2.0.0".into(),
        strategies_version: "2.0.0".into(),
        last_update_check_at: Some("2026-12-07T21:00:00.000Z".into()),
        auto_update_enabled: true,
        elevated: true,
        engine_installed: true,
    };

    let path = PathVerdict {
        youtube: AvailabilityStatus::Available,
        discord_web: AvailabilityStatus::Available,
        discord_voice: AvailabilityStatus::Available,
    };

    let mk_hosts = |apex_ok: bool, yt_api_ok: bool| -> Vec<DiagnosticHostDetail> {
        vec![
            DiagnosticHostDetail {
                host: "www.youtube.com".into(),
                service: "youtube".into(),
                ok: apex_ok,
                latency_ms: if apex_ok { Some(48) } else { None },
                note: if apex_ok {
                    "HTTPS 200".into()
                } else {
                    "HTTPS failed: connection reset".into()
                },
                critical: false,
            },
            DiagnosticHostDetail {
                host: "i.ytimg.com".into(),
                service: "youtube".into(),
                ok: true,
                latency_ms: Some(42),
                note: "HTTPS 404".into(),
                critical: true,
            },
            DiagnosticHostDetail {
                host: "youtubei.googleapis.com".into(),
                service: "youtube".into(),
                ok: yt_api_ok,
                latency_ms: if yt_api_ok { Some(90) } else { None },
                note: if yt_api_ok {
                    "HTTPS 405".into()
                } else {
                    "HTTPS failed: connection reset".into()
                },
                critical: true,
            },
            DiagnosticHostDetail {
                host: "discord.com".into(),
                service: "discord".into(),
                ok: true,
                latency_ms: Some(28),
                note: "HTTPS 200".into(),
                critical: true,
            },
            DiagnosticHostDetail {
                host: "gateway.discord.gg".into(),
                service: "discord".into(),
                ok: true,
                latency_ms: Some(36),
                note: "HTTPS 404".into(),
                critical: true,
            },
            DiagnosticHostDetail {
                host: "discord.media:2053".into(),
                service: "discord".into(),
                ok: true,
                latency_ms: Some(24),
                note: "TCP:2053 OK".into(),
                critical: false,
            },
            DiagnosticHostDetail {
                host: "cdn.discordapp.com".into(),
                service: "discord".into(),
                ok: true,
                latency_ms: Some(40),
                note: "HTTPS 403".into(),
                critical: false,
            },
            DiagnosticHostDetail {
                host: "stun.cloudflare.com:3478".into(),
                service: "discord".into(),
                ok: true,
                latency_ms: Some(22),
                note: "UDP/STUN OK".into(),
                critical: false,
            },
        ]
    };

    let mk_row = |id: &str,
                  name: &str,
                  score: u32,
                  soft: u32,
                  success: bool,
                  apex_ok: bool,
                  yt_api_ok: bool|
     -> DiagnosticStrategyResult {
        DiagnosticStrategyResult {
            id: id.into(),
            name: name.into(),
            strategy_type: "general".into(),
            success,
            latency_ms: Some(24),
            latency_median_ms: Some(40),
            latency_max_ms: Some(90),
            score,
            soft_score: soft,
            services: vec![
                DiagnosticServiceScore {
                    service: "youtube".into(),
                    score: if success { 78 } else { 12 },
                    ok: success,
                    latency_ms: Some(42),
                },
                DiagnosticServiceScore {
                    service: "discord".into(),
                    score: if success { 88 } else { 10 },
                    ok: success,
                    latency_ms: Some(28),
                },
            ],
            hosts: mk_hosts(apex_ok, yt_api_ok),
            notes: if success {
                "6/8 probes ok | soft 42 | rank sample | youtube 78 | discord 88".into()
            } else {
                "Weak: youtube, discord | sample FAIL row for release fixture".into()
            },
            tested_at: "2026-12-07T21:36:10.000Z".into(),
            path_verdict: Some(path.clone()),
        }
    };

    let results = vec![
        mk_row(
            "r1",
            "general (FAKE TLS AUTO ALT2)",
            86,
            42,
            true,
            false,
            true,
        ),
        mk_row("r2", "general (FAKE TLS AUTO ALT)", 85, 42, true, false, true),
        mk_row("r3", "general (ALT14)", 84, 40, true, false, true),
        mk_row("r4", "general (ALT4)", 83, 40, true, false, true),
        mk_row("r5", "general (ALT7)", 82, 38, true, false, false),
        mk_row("r6", "general", 80, 36, true, false, true),
        mk_row(
            "r7",
            "general (FAKE TLS AUTO ALT4)",
            48,
            12,
            false,
            false,
            true,
        ),
        mk_row("r8", "general (EXP)", 0, 0, false, false, false),
    ];

    let run = DiagnosticRun {
        id: "sample-smart-check".into(),
        phase: DiagnosticPhase::Completed,
        progress: 100,
        current_strategy: None,
        tested_count: results.len() as u32,
        total_count: results.len() as u32,
        working_count: results.iter().filter(|r| r.success).count() as u32,
        started_at: Some("2026-12-07T21:35:00.000Z".into()),
        finished_at: Some("2026-12-07T21:36:40.000Z".into()),
        results,
        is_demo: true,
        path_verdict: Some(path),
    };

    (run, system)
}

fn pdf_page_stream(lines: &[(bool, String)], page_no: usize, page_count: usize) -> String {
    let mut s = String::new();

    // Black header band
    s.push_str("0 0 0 rg\n");
    s.push_str("0 742 612 50 re f\n");
    s.push_str("0 0 0 RG\n1.2 w\n36 736 m 576 736 l S\n");

    // Wordmark
    s.push_str("1 1 1 rg\n");
    s.push_str("BT /F2 18 Tf 36 760 Td (zapp) Tj ET\n");
    s.push_str("BT /F1 9 Tf 88 762 Td (smart check report) Tj ET\n");

    // Real brand PNG, top-right
    s.push_str("q\n36 0 0 36 528 748 cm\n/Im1 Do\nQ\n");

    let mut y = 714.0_f32;
    for (bold, line) in lines {
        if y < 56.0 {
            break;
        }
        if line.is_empty() {
            y -= 10.0;
            continue;
        }
        let font = if *bold { "/F2" } else { "/F1" };
        let size = if *bold { 9.5 } else { 8.5 };
        s.push_str("0 0 0 rg\n");
        s.push_str(&format!(
            "BT {font} {size:.1} Tf 40 {y:.1} Td ({}) Tj ET\n",
            pdf_escape(line)
        ));
        y -= if *bold { 13.0 } else { 11.0 };
    }

    s.push_str("0 0 0 RG\n0.6 w\n36 42 m 576 42 l S\n");
    s.push_str("0 0 0 rg\n");
    s.push_str(&format!(
        "BT /F1 8 Tf 36 28 Td ({}) Tj ET\n",
        pdf_escape(&format!("{REPO_URL}"))
    ));
    s.push_str(&format!(
        "BT /F1 8 Tf 500 28 Td ({page_no} / {page_count}) Tj ET\n"
    ));

    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_sample_smart_check_pdf_for_release() {
        let (run, system) = sample_diagnostics_run();
        let bytes = build_pdf(&run, &system).expect("sample pdf");
        assert!(bytes.starts_with(b"%PDF"));
        let out = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("docs")
            .join("screenshots")
            .join("sample-smart-check-report.pdf");
        fs::create_dir_all(out.parent().unwrap()).ok();
        fs::write(&out, &bytes).expect("write sample pdf");
        assert!(out.is_file());
    }
}
