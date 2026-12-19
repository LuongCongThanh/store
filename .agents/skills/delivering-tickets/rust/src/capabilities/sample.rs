//! Colours of a mockup PNG without opening the image: the darkest (ink) and lightest (background) pixel of each region
//! and, with `--ink`, the opacity the region implies (design tools often export a faded label as the base colour).
use super::png::{decode, Image};
use crate::{Args, Output};
use std::fs;

type Colour = [u8; 3];

fn hex(c: Colour) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}
fn parse_hex(text: &str) -> Option<Colour> {
    let digits = text.strip_prefix('#').unwrap_or(text);
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(digits, 16).ok()?;
    Some([(value >> 16) as u8, (value >> 8) as u8, value as u8])
}
fn region(image: &Image, text: &str) -> Result<(Colour, Colour), String> {
    let numbers: Option<Vec<usize>> = text.split(',').map(|n| n.trim().parse().ok()).collect();
    let [x0, y0, w, h] = numbers.as_deref().unwrap_or(&[]) else {
        return Err("region must be x,y,w,h with whole numbers, w and h > 0".into());
    };
    if *w == 0 || *h == 0 {
        return Err("region must be x,y,w,h with whole numbers, w and h > 0".into());
    }
    let inside = |start: &usize, length: &usize, size| {
        start.checked_add(*length).is_some_and(|end| end <= size)
    };
    if !inside(x0, w, image.width) || !inside(y0, h, image.height) {
        return Err(format!(
            "region {text} is outside the {}x{} image",
            image.width, image.height
        ));
    }
    let sum = |c: &Colour| c.iter().map(|v| u32::from(*v)).sum::<u32>();
    let mut darkest = image.pixel(*x0, *y0);
    let mut lightest = darkest;
    for x in *x0..x0 + w {
        for y in *y0..y0 + h {
            let pixel = image.pixel(x, y);
            if sum(&pixel) < sum(&darkest) {
                darkest = pixel
            }
            if sum(&pixel) > sum(&lightest) {
                lightest = pixel
            }
        }
    }
    Ok((darkest, lightest))
}
/// Read on the channel where ink and background differ most; nothing when they are the same colour.
fn opacity(ink: Colour, darkest: Colour, background: Colour) -> Option<f64> {
    let span = |i: usize| f64::from(background[i]) - f64::from(ink[i]);
    let channel = (1..3).fold(0, |best, i| {
        if span(i).abs() > span(best).abs() {
            i
        } else {
            best
        }
    });
    let seen = f64::from(background[channel]) - f64::from(darkest[channel]);
    let ratio = (span(channel) != 0.).then(|| seen / span(channel))?;
    Some((ratio * 100.).round() / 100. + 0.)
}

pub fn run(a: &Args, usage: &str) -> Output {
    let [file, regions @ ..] = a.words.as_slice() else {
        return Err(usage.into());
    };
    if regions.is_empty() {
        return Err(usage.into());
    }
    let given = a.get("ink");
    let ink = parse_hex(given);
    if !given.is_empty() && ink.is_none() {
        return Err("--ink must be #rrggbb".into());
    }
    let image = decode(&fs::read(file).map_err(|e| format!("{file}: {e}"))?)?;
    let mut lines = vec![format!("{file}: {}x{}", image.width, image.height)];
    for text in regions {
        let (darkest, background) = region(&image, text)?;
        let implied = ink
            .and_then(|ink| opacity(ink, darkest, background))
            .map_or(String::new(), |o| format!(" · opacity of {given} ≈ {o}"));
        lines.push(format!(
            "{text}: ink {} · bg {}{implied}",
            hex(darkest),
            hex(background)
        ));
    }
    Ok((0, lines.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_and_opacity() {
        assert_eq!(hex([1, 171, 255]), "#01abff");
        assert_eq!(parse_hex("292929"), Some([41; 3]));
        assert_eq!(
            (parse_hex("zzz"), parse_hex("#+12345"), parse_hex("")),
            (None, None, None)
        );
        assert_eq!(opacity([41; 3], [148; 3], [255; 3]), Some(0.5));
        assert_eq!(opacity([255, 0, 255], [255, 128, 255], [255; 3]), Some(0.5));
        assert_eq!(opacity([255; 3], [0; 3], [255; 3]), None);
    }
}
