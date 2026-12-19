//! Ranks the SVG icons of a folder by how many absolute moveto points they share with a design icon. Icon names
//! mislead ("refresh" may be a dashed circle), geometry does not.
use crate::{state::word, Args, Output, Value};
use regex::Regex;
use std::{fs, path::Path};

const TOLERANCE: f64 = 0.003;
type Point = (f64, f64);

/// Points normalised to the icon's own viewBox (0..1), so a 20-unit design icon and a 24-unit library icon compare.
fn moveto_points(svg: &str) -> Vec<Point> {
    let re = |p: &str| Regex::new(p).unwrap();
    let number = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
    let view = re(r#"viewBox="\s*(-?[\d.]+)[\s,]+(-?[\d.]+)[\s,]+([\d.]+)[\s,]+([\d.]+)\s*""#);
    let size = |name: &str| {
        let found = re(&format!(r#"{name}="([\d.]+)"#)).captures(svg);
        found.map_or(24., |c| number(&c[1]))
    };
    let (x0, y0, width, height) = match view.captures(svg) {
        Some(c) => (number(&c[1]), number(&c[2]), number(&c[3]), number(&c[4])),
        None => (0., 0., size("width"), size("height")),
    };
    let moveto = re(r"M\s*(-?[\d.]+)[\s,]+(-?[\d.]+)");
    re(r#"\sd="([^"]+)""#)
        .captures_iter(svg)
        .flat_map(|path| {
            let d = path.get(1).unwrap().as_str();
            let point =
                |c: regex::Captures| ((number(&c[1]) - x0) / width, (number(&c[2]) - y0) / height);
            moveto.captures_iter(d).map(point).collect::<Vec<_>>()
        })
        .collect()
}
fn hits(target: &[Point], candidate: &[Point]) -> usize {
    let near =
        |a: &Point, b: &Point| (a.0 - b.0).abs() < TOLERANCE && (a.1 - b.1).abs() < TOLERANCE;
    target
        .iter()
        .filter(|p| candidate.iter().any(|c| near(p, c)))
        .count()
}
fn svg_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            svg_files(&path, out)?
        } else if path.extension().is_some_and(|e| e == "svg") {
            out.push(path)
        }
    }
    Ok(())
}

pub fn run(cfg: &Value, a: &Args, usage: &str) -> Output {
    let file = a.words.first().ok_or(usage)?;
    let dir = match a.get("dir") {
        "" => word(&cfg["capabilities"]["design-assets"]["iconDir"]),
        dir => dir,
    };
    if dir.is_empty() || !Path::new(dir).exists() {
        let shown = if dir.is_empty() {
            "(set --dir or capabilities.design-assets.iconDir)"
        } else {
            dir
        };
        return Err(format!("icon folder not found: {shown}"));
    }
    let top = match a.get("top") {
        "" => 5,
        n => n.parse().map_err(|_| "--top must be a whole number")?,
    };
    let design = fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let target = moveto_points(&design);
    if target.is_empty() {
        return Err("the design SVG has no absolute moveto (M x y) in any path".into());
    }
    let mut files = vec![];
    svg_files(Path::new(dir), &mut files)?;
    let mut ranked = vec![];
    for path in files {
        let candidate = moveto_points(&String::from_utf8_lossy(
            &fs::read(&path).map_err(|e| e.to_string())?,
        ));
        let hits = hits(&target, &candidate);
        if hits > 0 {
            let name = path
                .strip_prefix(dir)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            ranked.push((
                std::cmp::Reverse(hits),
                candidate.len().saturating_sub(hits),
                name,
            ))
        }
    }
    ranked.sort();
    let mut lines = vec![format!("design moveto points: {}", target.len())];
    lines.extend(ranked.iter().take(top).map(|(hits, extra, name)| {
        format!("{name}: {}/{} match, {extra} extra", hits.0, target.len())
    }));
    if ranked.is_empty() {
        lines.push("NO MATCH: add the design icon to the project as its own SVG component".into())
    }
    Ok((0, lines.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_are_scaled_by_the_view_box_or_the_size() {
        let svg = r#"<svg viewBox="0 0 48 48"><path d="M24 4 L30 30"/><path d="M8 8 l1 1"/></svg>"#;
        assert_eq!(moveto_points(svg), [(0.5, 4. / 48.), (8. / 48., 8. / 48.)]);
        assert_eq!(
            moveto_points(r#"<svg width="10" height="10"><path d="M5,5"/></svg>"#),
            [(0.5, 0.5)]
        );
        assert_eq!(
            moveto_points(r#"<svg viewBox="-12 -12 24 24"><path d="M0 0M12 12"/></svg>"#),
            [(0.5, 0.5), (1., 1.)]
        );
        assert_eq!(hits(&[(0.5, 0.5)], &[(0.501, 0.5), (0., 0.)]), 1);
        assert_eq!(hits(&[(0.5, 0.5)], &[(0.51, 0.5)]), 0);
    }
}
