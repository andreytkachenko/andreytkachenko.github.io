//! cv2pdf — build the site's CV page as a polished A4 PDF from its markdown source.
//!
//! A small markdown subset (headings, paragraphs, bullet lists, **bold**, links,
//! autolinks, `code` spans, `<img>`, `---` rules) is translated to HTML and rendered
//! to paginated A4 by printpdf's layout engine. The DejaVu Sans faces are embedded,
//! so the output does not depend on the build host's fontconfig.
//!
//! ```bash
//! cargo run --release -p cv2pdf -- -i cv.markdown -o _uploads/cv.pdf
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{fs, process};

use printpdf::{
    Actions, Base64OrRaw, FontId, GeneratePdfOptions, HighlightingMode, LinkAnnotation, Op,
    PdfDocument, PdfFontHandle, PdfSaveOptions, Pt, Rect, TextItem,
};

const PHOTO_WIDTH_PT: u32 = 96;

struct FontSet {
    regular: Vec<u8>,
    bold: Vec<u8>,
    mono: Vec<u8>,
}

fn die(msg: &str) -> ! {
    eprintln!("cv2pdf: {msg}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = PathBuf::from("cv.markdown");
    let mut output = PathBuf::from("cv.pdf");
    let mut font_dir: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-i" | "--input" => {
                i += 1;
                input = PathBuf::from(args.get(i).unwrap_or_else(|| die("missing value for -i")));
            }
            "-o" | "--out" => {
                i += 1;
                output = PathBuf::from(args.get(i).unwrap_or_else(|| die("missing value for -o")));
            }
            "-f" | "--font-dir" => {
                i += 1;
                font_dir = Some(PathBuf::from(args.get(i).unwrap_or_else(|| die("missing value for -f"))));
            }
            "-h" | "--help" => {
                println!("usage: cv2pdf [-i cv.markdown] [-o cv.pdf] [-f <font dir with DejaVu*.ttf>]");
                return;
            }
            other => die(&format!("unknown argument: {other}")),
        }
        i += 1;
    }

    let md = fs::read_to_string(&input)
        .unwrap_or_else(|e| die(&format!("cannot read {}: {e}", input.display())));

    let fonts = load_fonts(font_dir.as_deref());
    let root = input.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));

    let mut images: BTreeMap<String, Base64OrRaw> = BTreeMap::new();
    let body = markdown_to_html(&md, root, &mut images);

    let mut fonts_map: BTreeMap<String, Base64OrRaw> = BTreeMap::new();
    fonts_map.insert("DejaVu Sans".into(), Base64OrRaw::Raw(fonts.regular));
    fonts_map.insert("DejaVu Sans Bold".into(), Base64OrRaw::Raw(fonts.bold));
    fonts_map.insert("DejaVu Sans Mono".into(), Base64OrRaw::Raw(fonts.mono));

    let options = GeneratePdfOptions {
        page_width: Some(210.0),
        page_height: Some(297.0),
        margin_top: Some(17.0),
        margin_right: Some(18.0),
        margin_bottom: Some(16.0),
        margin_left: Some(18.0),
        show_page_numbers: Some(true),
        footer_text: Some("www.aidev.ru".into()),
        skip_first_page: Some(true),
        ..Default::default()
    };

    let mut warnings = Vec::new();
    let html = format!("<!DOCTYPE html><html><head><meta charset=\"utf-8\"><style>{}</style></head><body>{}</body></html>", STYLE, body);
    let mut pdf = PdfDocument::from_html(&html, &images, &fonts_map, &options, &mut warnings)
        .unwrap_or_else(|e| die(&format!("rendering failed: {e}")));

    // The layout engine styles <a> but does not emit link annotations, so we add them
    // ourselves on top of the rendered text spans.
    let links = collect_links(&md);
    add_link_annotations(&mut pdf, &links);

    let now = printpdf::DateTime::now();
    let name = md.lines()
        .find_map(|l| l.strip_prefix("### ").map(|s| s.trim().to_string()))
        .unwrap_or_else(|| "CV".into());
    pdf.metadata.info.document_title = format!("{name} — CV");
    pdf.metadata.info.author = "Andrey Tkachenko".into();
    pdf.metadata.info.creator = "cv2pdf".into();
    pdf.metadata.info.creation_date = now;
    pdf.metadata.info.modification_date = now;
    pdf.metadata.info.metadata_date = now;

    for w in &warnings {
        eprintln!("cv2pdf: warning (page {}, op {}): {}", w.page, w.op_id, w.msg);
    }

    let bytes = pdf.save(&PdfSaveOptions::default(), &mut warnings);
    if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).ok();
    }
    fs::write(&output, &bytes).unwrap_or_else(|e| die(&format!("cannot write {}: {e}", output.display())));
    println!(
        "cv2pdf: wrote {} ({} pages, {} bytes)",
        output.display(),
        pdf.page_count(),
        bytes.len()
    );
}

const STYLE: &str = r#"
body { font-family: "DejaVu Sans"; font-size: 10.5pt; color: #21252b; line-height: 1.42; margin: 0; }
h1 { font-family: "DejaVu Sans Bold"; font-size: 15pt; color: #173a5e; margin: 16pt 0 8pt 0;
     padding-bottom: 4pt; border-bottom: 1.5pt solid #173a5e; }
h2 { font-family: "DejaVu Sans Bold"; font-size: 13pt; color: #173a5e; margin: 12pt 0 6pt 0; }
h3 { font-family: "DejaVu Sans Bold"; font-size: 12pt; color: #21252b; margin: 12pt 0 5pt 0; }
h4 { font-family: "DejaVu Sans Bold"; font-size: 11pt; color: #173a5e; margin: 11pt 0 4pt 0; }
p  { margin: 0 0 7pt 0; }
ul { margin: 0 0 8pt 0; padding-left: 16pt; }
li { margin: 0 0 3pt 0; }
a  { color: #0b5394; }
strong { font-family: "DejaVu Sans Bold"; }
code { font-family: "DejaVu Sans Mono"; font-size: 9.5pt; color: #8a3b12; }
hr { border: none; border-top: 0.75pt solid #b8c0c8; margin: 12pt 0; }
.photo { text-align: right; margin: 2pt 0 8pt 0; }
"#;

fn load_fonts(dir: Option<&Path>) -> FontSet {
    let candidates: Vec<PathBuf> = match dir {
        Some(d) => vec![d.to_path_buf()],
        None => vec![
            PathBuf::from("/usr/share/fonts/TTF"),
            PathBuf::from("/usr/share/fonts/dejavu"),
            PathBuf::from("/usr/share/fonts/truetype/dejavu"),
            PathBuf::from("/usr/share/fonts"),
            PathBuf::from("/System/Library/Fonts/Supplemental"),
            PathBuf::from("C:\\Windows\\Fonts"),
        ],
    };

    let pick = |names: &[&str]| -> Option<Vec<u8>> {
        for dir in &candidates {
            for name in names {
                let p = dir.join(name);
                if p.is_file() {
                    return fs::read(&p).ok();
                }
            }
        }
        None
    };

    FontSet {
        regular: pick(&["DejaVuSans.ttf", "DejaVuSansBook.ttf", "LiberationSans-Regular.ttf"])
            .unwrap_or_else(|| die("cannot find a DejaVu Sans regular TTF; pass -f <font dir>")),
        bold: pick(&["DejaVuSans-Bold.ttf", "LiberationSans-Bold.ttf"])
            .unwrap_or_else(|| die("cannot find a DejaVu Sans bold TTF; pass -f <font dir>")),
        mono: pick(&["DejaVuSansMono.ttf", "LiberationMono-Regular.ttf"])
            .unwrap_or_else(|| die("cannot find a DejaVu Sans mono TTF; pass -f <font dir>")),
    }
}

/// Translate the markdown subset used by the site pages to HTML.
fn markdown_to_html(md: &str, root: &Path, images: &mut BTreeMap<String, Base64OrRaw>) -> String {
    let mut out = String::new();
    let mut in_list = false;
    let mut in_comment = false;
    let mut in_front = false;
    let mut seen_content = false;
    let mut html_skip = 0usize;
    let mut para: Vec<String> = Vec::new();

    let flush_para = |out: &mut String, para: &mut Vec<String>| {
        if !para.is_empty() {
            out.push_str("<p>");
            let joined = para.join(" ");
            out.push_str(&inlines(&joined));
            out.push_str("</p>\n");
            para.clear();
        }
    };

    for raw in md.lines() {
        let line = raw.trim_end();

        if in_comment {
            if line.contains("-->") {
                in_comment = false;
            }
            continue;
        }
        if line.starts_with("<!--") {
            if !line.contains("-->") {
                in_comment = true;
            }
            continue;
        }

        // YAML front matter: a leading `---` block is skipped whole.
        if in_front {
            if line.trim() == "---" {
                in_front = false;
            }
            continue;
        }
        if !seen_content && line.trim() == "---" {
            in_front = true;
            continue;
        }
        seen_content = true;

        // heading
        let hashes = line.chars().take_while(|c| *c == '#').count();
        if (1..=6).contains(&hashes) && line.as_bytes().get(hashes) == Some(&b' ') {
            flush_para(&mut out, &mut para);
            close_list(&mut out, &mut in_list);
            let text = inlines(line[hashes..].trim());
            out.push_str(&format!("<h{hashes}>{text}</h{hashes}>\n"));
            continue;
        }

        // horizontal rule
        if line.trim_start().chars().all(|c| c == '-' || c == '*') && line.trim_start().len() >= 3 {
            flush_para(&mut out, &mut para);
            close_list(&mut out, &mut in_list);
            out.push_str("<hr/>\n");
            continue;
        }

        // bullet list item
        if let Some(rest) = line.trim_start().strip_prefix("- ").or_else(|| line.trim_start().strip_prefix("* ")) {
            if !in_list {
                flush_para(&mut out, &mut para);
                out.push_str("<ul>\n");
                in_list = true;
            }
            out.push_str(&format!("<li>{}</li>\n", inlines(rest.trim())));
            continue;
        }

        // A line that is only a link to a .pdf file (markdown or HTML) is the
        // "download this PDF" button of the web page: skip it in the PDF itself.
        if is_pdf_download_line(line.trim()) {
            continue;
        }

        // Multi-line HTML block (e.g. a styled button split across source lines):
        // skip the whole block — the line-based parser cannot render it anyway.
        if html_skip > 0 {
            html_skip = html_skip.saturating_sub(line.matches('>').count());
            continue;
        }
        let trimmed = line.trim();
        if trimmed.starts_with('<') {
            let opens = trimmed.matches('<').count();
            let closes = trimmed.matches('>').count();
            if closes < opens {
                html_skip = opens - closes;
                continue;
            }
        }

        // <img .../> line
        if line.trim_start().starts_with("<img") {
            flush_para(&mut out, &mut para);
            close_list(&mut out, &mut in_list);
            if let Some(tag) = img_tag(line, root, images) {
                out.push_str(&format!("<div class=\"photo\">{tag}</div>\n"));
            }
            continue;
        }

        // blank line
        if line.trim().is_empty() {
            flush_para(&mut out, &mut para);
            close_list(&mut out, &mut in_list);
            continue;
        }

        para.push(line.trim().to_string());
    }
    flush_para(&mut out, &mut para);
    close_list(&mut out, &mut in_list);
    out
}

fn close_list(out: &mut String, in_list: &mut bool) {
    if *in_list {
        out.push_str("</ul>\n");
        *in_list = false;
    }
}

/// Inline markdown: **bold**, `code`, [text](url), <https://...> autolinks, escaping.
fn inlines(s: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];

        if c == '&' {
            out.push_str("&amp;");
            i += 1;
        } else if c == '<' {
            // autolink <https://...>
            let mut j = i + 1;
            while j < chars.len() && chars[j] != '>' && !chars[j].is_whitespace() {
                j += 1;
            }
            if j < chars.len() && chars[j] == '>' {
                let url: String = chars[i + 1..j].iter().collect();
                if url.starts_with("http://") || url.starts_with("https://") {
                    out.push_str(&format!("<a href=\"{url}\">{url}</a>"));
                    i = j + 1;
                    continue;
                }
            }
            out.push_str("&lt;");
            i += 1;
        } else if c == '>' {
            out.push_str("&gt;");
            i += 1;
        } else if c == '`' {
            if let Some(end) = chars[i + 1..].iter().position(|&c| c == '`') {
                let code: String = chars[i + 1..i + 1 + end].iter().collect();
                out.push_str(&format!("<code>{}</code>", escape(&code)));
                i += end + 2;
            } else {
                out.push('`');
                i += 1;
            }
        } else if c == '*' && i + 1 < chars.len() && chars[i + 1] == '*' {
            // find closing **
            let mut j = i + 2;
            let mut found = None;
            while j + 1 < chars.len() {
                if chars[j] == '*' && chars[j + 1] == '*' {
                    found = Some(j);
                    break;
                }
                j += 1;
            }
            match found {
                Some(end) => {
                    let inner: String = chars[i + 2..end].iter().collect();
                    out.push_str(&format!("<strong>{}</strong>", inlines(&inner)));
                    i = end + 2;
                }
                None => {
                    out.push_str("**");
                    i += 2;
                }
            }
        } else if c == '[' {
            // [text](url)
            if let Some(end) = chars[i + 1..].iter().position(|&c| c == ']') {
                let bracket = i + 1 + end; // absolute index of ']'
                let text: String = chars[i + 1..bracket].iter().collect();
                if bracket + 1 < chars.len() && chars[bracket + 1] == '(' {
                    if let Some(close) = chars[bracket + 2..].iter().position(|&c| c == ')') {
                        let url: String = chars[bracket + 2..bracket + 2 + close].iter().collect();
                        out.push_str(&format!(
                            "<a href=\"{}\">{}</a>",
                            escape(&url),
                            inlines(&text)
                        ));
                        i = bracket + 2 + close + 1;
                        continue;
                    }
                }
            }
            out.push('[');
            i += 1;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Turn a markdown `<img ...>` line into an embedded image tag with explicit pt size.
fn img_tag(line: &str, root: &Path, images: &mut BTreeMap<String, Base64OrRaw>) -> Option<String> {
    let src = attr(line, "src")?;
    let key = src.rsplit('/').next().unwrap_or(&src).to_string();

    // Site URLs like /uploads/me.jpg map to the repo's _uploads/ directory.
    let mut candidates = vec![root.join(src.trim_start_matches('/'))];
    let underscored = src.trim_start_matches('/');
    let underscored = format!("_{}", underscored);
    candidates.push(root.join(underscored.trim_start_matches('/')));

    let Some(path) = candidates.iter().find(|p| p.is_file()) else {
        eprintln!("cv2pdf: image not found: {src}");
        return None;
    };
    let Ok(bytes) = fs::read(path) else {
        eprintln!("cv2pdf: cannot read {}", path.display());
        return None;
    };
    let (w, h) = image_size(&bytes).unwrap_or((200, 150));
    let height = ((PHOTO_WIDTH_PT as f64) * (h as f64) / (w as f64)).round() as u32;
    images.insert(key.clone(), Base64OrRaw::Raw(bytes));
    Some(format!(
        "<img src=\"{key}\" width=\"{PHOTO_WIDTH_PT}\" height=\"{height}\" alt=\"\">"
    ))
}

fn attr(line: &str, name: &str) -> Option<String> {
    let idx = line.find(name)?;
    let rest = &line[idx + name.len()..];
    let rest = rest.strip_prefix('=').unwrap_or(rest);
    let rest = rest.trim_start();
    let quoted = rest.starts_with('"') || rest.starts_with('\'');
    let end = if quoted {
        rest[1..].find(rest.chars().next().unwrap()).map(|p| p + 1)?
    } else {
        rest.find(|c: char| c.is_whitespace() || c == '/').unwrap_or(rest.len())
    };
    let value = if quoted { &rest[1..end] } else { &rest[..end] };
    Some(value.to_string())
}

/// Decode JPEG (SOF marker) or PNG (IHDR) dimensions.
fn image_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() > 24 && bytes[1] == 0x89 && bytes[8..11] == *b"PNG" {
        return Some((
            u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]),
            u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]),
        ));
    }
    if bytes.len() > 4 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
        let mut i = 2;
        while i + 9 < bytes.len() {
            if bytes[i] != 0xFF {
                i += 1;
                continue;
            }
            let marker = bytes[i + 1];
            if (0xC0..=0xCF).contains(&marker) && ![0xC4, 0xC8, 0xCC].contains(&marker) {
                let h = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]) as u32;
                let w = u16::from_be_bytes([bytes[i + 7], bytes[i + 8]]) as u32;
                return Some((w, h));
            }
            let seg_len = u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
            i += 2 + seg_len;
        }
    }
    None
}

/// Collect (display text, url) pairs for every link in the markdown source, in
/// document order. Autolinks display the URL itself; `[text](url)` links display `text`.
fn collect_links(md: &str) -> Vec<(String, String)> {
    let mut links: Vec<(String, String)> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let push = |links: &mut Vec<(String, String)>,
                seen: &mut std::collections::HashSet<String>,
                display: String,
                url: String| {
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return;
        }
        if seen.insert(url.clone()) {
            links.push((display, url));
        }
    };

    for line in body_lines(md) {
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            match chars[i] {
                '<' => {
                    if let Some(end) = chars[i + 1..].iter().position(|&c| c == '>') {
                        let inner: String = chars[i + 1..i + 1 + end].iter().collect();
                        push(&mut links, &mut seen, inner.clone(), inner);
                        i += end + 2;
                        continue;
                    }
                    i += 1;
                }
                '[' => {
                    if let Some(close) = chars[i + 1..].iter().position(|&c| c == ']') {
                        let text: String = chars[i + 1..i + 1 + close].iter().collect();
                        let after = i + 1 + close + 1;
                        if after < chars.len() && chars[after] == '(' {
                            if let Some(end) = chars[after + 1..].iter().position(|&c| c == ')') {
                                let url: String = chars[after + 1..after + 1 + end].iter().collect();
                                let display = plain(&text);
                                push(&mut links, &mut seen, display, url);
                                i = after + 1 + end + 1;
                                continue;
                            }
                        }
                    }
                    i += 1;
                }
                _ => i += 1,
            }
        }
    }
    links
}

/// True for a short line whose only link points to a .pdf file.
fn is_pdf_download_line(s: &str) -> bool {
    if s.len() > 300 {
        return false;
    }
    if s.starts_with('[') && s.ends_with(')') {
        if let Some(open) = s.find("](") {
            let url = &s[open + 2..s.len() - 1];
            if url.ends_with(".pdf") {
                return true;
            }
        }
    }
    if let Some(h) = s.find("href=") {
        let rest = s[h + 5..].trim_start_matches('"').trim_start_matches('\'');
        if let Some(end) = rest.find(|c| c == '"' || c == '\'') {
            if rest[..end].ends_with(".pdf") {
                return true;
            }
        }
    }
    false
}

/// Lines of the document body: the YAML front matter block is removed.
fn body_lines(md: &str) -> Vec<&str> {
    let all: Vec<&str> = md.lines().collect();
    let mut start = 0;
    if all.first().map(|l| l.trim()) == Some("---") {
        if let Some(end) = all[1..].iter().position(|l| l.trim() == "---") {
            start = end + 1;
        }
    }
    all[start..].to_vec()
}

/// Link display text without the markdown formatting markers.
fn plain(s: &str) -> String {
    s.chars()
        .filter(|c| *c != '*' && *c != '`')
        .collect::<String>()
        .trim()
        .to_string()
}

/// The layout engine styles `<a>` but does not emit PDF link annotations, so walk the
/// rendered ops, find the spans that hold our link texts and put a URI annotation over
/// each of them. Text in the ops is shaped (`TextItem::GlyphIds`), so each span's string
/// is rebuilt from the per-glyph `cid` text.
fn add_link_annotations(pdf: &mut PdfDocument, links: &[(String, String)]) {
    if links.is_empty() {
        return;
    }
    let spans_per_page: Vec<Vec<Span>> =
        pdf.pages.iter().map(|page| collect_spans(pdf, page)).collect();
    for (page, spans) in pdf.pages.iter_mut().zip(spans_per_page) {
        if spans.is_empty() {
            continue;
        }
        // Group spans into lines: same baseline (within half a point), left to right.
        let mut lines: Vec<Vec<usize>> = Vec::new();
        for (i, span) in spans.iter().enumerate() {
            if let Some(line) = lines.iter_mut().find(|l| {
                (spans[l[0]].y - span.y).abs() < 0.5
            }) {
                line.push(i);
            } else {
                lines.push(vec![i]);
            }
        }
        for mut line in lines {
            line.sort_by(|a, b| spans[*a].x.partial_cmp(&spans[*b].x).unwrap_or(std::cmp::Ordering::Equal));
            // Concatenated line text and a char-index -> (span, char-in-span) map.
            let mut concat = String::new();
            let mut pos_of: Vec<(usize, usize)> = Vec::new();
            for (li, &si) in line.iter().enumerate() {
                for (ci, ch) in spans[si].text.chars().enumerate() {
                    pos_of.push((li, ci));
                    concat.push(ch);
                }
            }
            for (display, url) in links {
                if display.is_empty() {
                    continue;
                }
                let mut search_from = 0;
                while let Some(rel) = concat[search_from..].find(display) {
                    let p_bytes = search_from + rel;
                    let p = concat[..p_bytes].chars().count();
                    let last = concat[..p_bytes + display.len()].chars().count() - 1;
                    // Word boundary: line start or a space right before the link.
                    let boundary = p == 0 || concat.as_bytes().get(p_bytes - 1) == Some(&b' ');
                    search_from = p_bytes + 1;
                    if !boundary {
                        continue;
                    }
                    let (span_a, ch_a) = pos_of[p];
                    let (span_b, ch_b) = pos_of[last];
                    let (a, b) = (line[span_a], line[span_b]);
                    let x0 = spans[a].x + prefix_width(&spans[a], ch_a);
                    let x1 = spans[b].x + prefix_width(&spans[b], ch_b + 1);
                    let asc = spans[a].asc;
                    let desc = spans[a].desc;
                    let y = spans[a].y;
                    let rect = Rect {
                        x: Pt(x0 - 0.5),
                        y: Pt(y + desc - 1.0),
                        width: Pt((x1 - x0) + 1.0),
                        height: Pt((asc - desc) + 1.5),
                        mode: None,
                        winding_order: None,
                    };
                    let link = LinkAnnotation::new(
                        rect,
                        Actions::uri(url.clone()),
                        None,
                        None,
                        Some(HighlightingMode::None),
                    );
                    page.ops.push(Op::LinkAnnotation { link });
                    break; // one annotation per link per page is enough
                }
            }
        }
    }
}

struct Span {
    x: f32,
    y: f32,
    /// Rebuilt text, one entry per glyph.
    text: String,
    /// Advance width of each glyph of `text`, in points.
    widths: Vec<f32>,
    asc: f32,
    desc: f32,
}

/// Rebuild positioned text spans from a page's ops.
fn collect_spans(pdf: &PdfDocument, page: &printpdf::ops::PdfPage) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut tx = 0.0f32;
    let mut ty = 0.0f32;
    let mut scale = 1.0f32;
    let mut font: Option<FontId> = None;
    let mut size = 10.0f32;
    for op in &page.ops {
        match op {
            Op::SetFont {
                font: PdfFontHandle::External(id),
                size: sz,
            } => {
                font = Some(id.clone());
                size = sz.0;
            }
            Op::SetFont {
                font: PdfFontHandle::Builtin(_),
                size: sz,
            } => {
                font = None;
                size = sz.0;
            }
            Op::SetTextMatrix { matrix } => {
                let m = matrix.as_array();
                tx = m[4];
                ty = m[5];
                scale = m[0].abs();
            }
            Op::ShowText { items } => {
                let Some(id) = font.clone() else {
                    continue;
                };
                let Some(pf) = pdf.resources.fonts.map.get(&id) else {
                    continue;
                };
                let pf = &pf.parsed_font;
                let upm = pf.pdf_font_metrics.units_per_em as f32;
                let eff = size * scale;
                let mut text = String::new();
                let mut widths = Vec::new();
                for item in items {
                    let TextItem::GlyphIds(glyphs) = item else {
                        continue;
                    };
                    for g in glyphs {
                        let w = match pf.get_glyph_width_internal(g.gid) {
                            Some(gw) => gw as f32 / upm * eff,
                            None => 0.0,
                        };
                        match &g.cid {
                            Some(s) if !s.is_empty() => {
                                text.push_str(s);
                                widths.push(w);
                            }
                            _ => {
                                // A glyph carrying no text of its own (e.g. a ligature
                                // continuation): attach its width to the last character.
                                if let (Some(last), Some(lw)) = (text.pop(), widths.last_mut()) {
                                    *lw += w;
                                    text.push(last);
                                }
                            }
                        }
                    }
                }
                if text.is_empty() {
                    continue;
                }
                spans.push(Span {
                    x: tx,
                    y: ty,
                    asc: pf.pdf_font_metrics.ascender as f32 / upm * eff,
                    desc: pf.pdf_font_metrics.descender as f32 / upm * eff,
                    text,
                    widths,
                });
            }
            _ => {}
        }
    }
    spans
}

/// Advance width of the first `chars` characters of `span.text`, in points.
fn prefix_width(span: &Span, chars: usize) -> f32 {
    span.widths.iter().take(chars).sum()
}
