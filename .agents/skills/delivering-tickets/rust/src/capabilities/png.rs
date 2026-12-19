//! Minimal PNG decoder: non-interlaced, bit depth 8 or 16, grey / RGB / palette / grey+alpha / RGBA.
//! Pixels come out as RGB composited over white, which is how a mockup is seen.
use miniz_oxide::inflate::decompress_to_vec_zlib_with_limit;

const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const MAX_BYTES: usize = 1 << 30;

#[derive(Debug)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    rgb: Vec<u8>,
}
impl Image {
    pub fn pixel(&self, x: usize, y: usize) -> [u8; 3] {
        let at = (y * self.width + x) * 3;
        [self.rgb[at], self.rgb[at + 1], self.rgb[at + 2]]
    }
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let p = i16::from(a) + i16::from(b) - i16::from(c);
    let distance = |v: u8| (p - i16::from(v)).abs();
    if distance(a) <= distance(b) && distance(a) <= distance(c) {
        a
    } else if distance(b) <= distance(c) {
        b
    } else {
        c
    }
}
fn u32_at(bytes: &[u8], at: usize) -> Option<usize> {
    let four = bytes.get(at..at + 4)?;
    Some(u32::from_be_bytes(four.try_into().ok()?) as usize)
}

pub fn decode(file: &[u8]) -> Result<Image, String> {
    let mut rest = file.strip_prefix(SIGNATURE).ok_or("not a PNG file")?;
    let (mut header, mut palette, mut transparency): (&[u8], &[u8], &[u8]) = (&[], &[], &[]);
    let mut data = vec![];
    while !rest.is_empty() {
        let length = u32_at(rest, 0).ok_or("the PNG file is cut off")?;
        let kind = rest.get(4..8).ok_or("the PNG file is cut off")?;
        let end = length.checked_add(8).ok_or("the PNG file is cut off")?;
        let body = rest.get(8..end).ok_or("the PNG file is cut off")?;
        match kind {
            b"IHDR" => header = body,
            b"PLTE" => palette = body,
            b"tRNS" => transparency = body,
            b"IDAT" => data.extend_from_slice(body),
            b"IEND" => break,
            _ => {}
        }
        rest = rest.get(end + 4..).unwrap_or(&[]);
    }
    if header.len() < 13 {
        return Err("PNG without IHDR".into());
    }
    let (width, height) = (u32_at(header, 0).unwrap(), u32_at(header, 4).unwrap());
    let (depth, colour) = (header[8], header[9]);
    if header[12] != 0 {
        return Err("interlaced PNG is not supported; re-export without interlacing".into());
    }
    let channels = match colour {
        0 | 3 => 1,
        2 => 3,
        4 => 2,
        6 => 4,
        _ => 0,
    };
    if channels == 0 || !matches!(depth, 8 | 16) {
        return Err(format!(
            "PNG bit depth {depth} / colour type {colour} is not supported"
        ));
    }
    let sample_size = usize::from(depth / 8);
    let step = channels * sample_size;
    let size = width
        .checked_mul(step)
        .and_then(|s| (s + 1).checked_mul(height));
    let size = size
        .filter(|s| *s <= MAX_BYTES)
        .ok_or("the PNG image is too large")?;
    let stride = width * step;
    let raw = decompress_to_vec_zlib_with_limit(&data, size)
        .map_err(|e| format!("bad PNG image data: {e}"))?;
    if raw.len() < size {
        return Err("bad PNG image data: too short".into());
    }
    let mut pixels = vec![0u8; stride * height];
    for y in 0..height {
        let line = &raw[y * (stride + 1)..(y + 1) * (stride + 1)];
        for x in 0..stride {
            let at = y * stride + x;
            let left = if x >= step { pixels[at - step] } else { 0 };
            let up = if y > 0 { pixels[at - stride] } else { 0 };
            let up_left = if y > 0 && x >= step {
                pixels[at - stride - step]
            } else {
                0
            };
            let predicted = match line[0] {
                0 => 0,
                1 => left,
                2 => up,
                3 => ((u16::from(left) + u16::from(up)) / 2) as u8,
                4 => paeth(left, up, up_left),
                filter => return Err(format!("bad PNG filter {filter}")),
            };
            pixels[at] = line[x + 1].wrapping_add(predicted);
        }
    }
    let mut rgb = Vec::with_capacity(width * height * 3);
    for pixel in pixels.chunks_exact(step) {
        // A 16-bit sample is big-endian: its first byte is the 8-bit value.
        let sample = |channel: usize| pixel[channel * sample_size];
        let (colours, alpha) = match colour {
            3 => {
                let entry = usize::from(sample(0));
                let c = palette
                    .get(entry * 3..entry * 3 + 3)
                    .ok_or("PNG colour outside its palette")?;
                (
                    [c[0], c[1], c[2]],
                    transparency.get(entry).copied().unwrap_or(255),
                )
            }
            0 => ([sample(0); 3], 255),
            4 => ([sample(0); 3], sample(1)),
            2 => ([sample(0), sample(1), sample(2)], 255),
            _ => ([sample(0), sample(1), sample(2)], sample(3)),
        };
        let alpha = f64::from(alpha);
        rgb.extend(
            colours.map(|v| ((f64::from(v) * alpha + 255. * (255. - alpha)) / 255.).round() as u8),
        );
    }
    Ok(Image { width, height, rgb })
}

#[cfg(test)]
mod tests {
    use super::*;
    use miniz_oxide::deflate::compress_to_vec_zlib;

    fn chunk(kind: &[u8], body: &[u8]) -> Vec<u8> {
        [&(body.len() as u32).to_be_bytes()[..], kind, body, &[0; 4]].concat()
    }
    struct Png {
        size: (usize, usize),
        colour: u8,
        depth: u8,
        interlace: u8,
        extra: Vec<u8>,
    }
    /// Row y uses filter y % 5, so a tall image exercises every filter of the decoder.
    fn encode(png: &Png, pixel: impl Fn(usize, usize) -> Vec<u8>) -> Vec<u8> {
        let (width, height) = png.size;
        let sample = |v: u8| if png.depth == 16 { vec![v, v] } else { vec![v] };
        let row = |y| {
            (0..width)
                .flat_map(|x| pixel(x, y))
                .flat_map(sample)
                .collect::<Vec<u8>>()
        };
        let rows: Vec<Vec<u8>> = (0..height).map(row).collect();
        let step = rows[0].len() / width;
        let mut raw = vec![];
        for (y, row) in rows.iter().enumerate() {
            raw.push((y % 5) as u8);
            for x in 0..row.len() {
                let left = if x >= step { row[x - step] } else { 0 };
                let up = if y > 0 { rows[y - 1][x] } else { 0 };
                let up_left = if y > 0 && x >= step {
                    rows[y - 1][x - step]
                } else {
                    0
                };
                let average = ((u16::from(left) + u16::from(up)) / 2) as u8;
                let predicted = [0, left, up, average, paeth(left, up, up_left)][y % 5];
                raw.push(row[x].wrapping_sub(predicted));
            }
        }
        let header = [
            &(width as u32).to_be_bytes()[..],
            &(height as u32).to_be_bytes(),
            &[png.depth, png.colour, 0, 0, png.interlace],
        ];
        [
            SIGNATURE.to_vec(),
            chunk(b"IHDR", &header.concat()),
            png.extra.clone(),
            chunk(b"IDAT", &compress_to_vec_zlib(&raw, 6)),
            chunk(b"IEND", &[]),
        ]
        .concat()
    }
    fn png(width: usize, height: usize, colour: u8) -> Png {
        Png {
            size: (width, height),
            colour,
            depth: 8,
            interlace: 0,
            extra: vec![],
        }
    }

    #[test]
    fn every_filter_and_colour_type() {
        let gradient =
            |x: usize, y: usize| vec![(x * 40) as u8, (y * 40) as u8, ((x + y) * 10) as u8];
        let image = decode(&encode(&png(6, 6, 2), gradient)).unwrap();
        assert_eq!((image.width, image.height), (6, 6));
        for (x, y) in (0..36).map(|i| (i % 6, i / 6)) {
            assert_eq!(image.pixel(x, y).to_vec(), gradient(x, y));
        }
        let first = |p: &Png, values: &[u8]| {
            decode(&encode(p, |_, _| values.to_vec()))
                .unwrap()
                .pixel(1, 0)
        };
        assert_eq!(first(&png(2, 2, 0), &[7]), [7, 7, 7]);
        assert_eq!(first(&png(2, 2, 4), &[0, 0]), [255, 255, 255]);
        assert_eq!(first(&png(2, 2, 6), &[41, 41, 41, 128]), [148, 148, 148]);
        let deep = Png {
            depth: 16,
            ..png(2, 2, 6)
        };
        assert_eq!(first(&deep, &[10, 20, 30, 255]), [10, 20, 30]);
    }

    #[test]
    fn a_palette_with_transparency() {
        let extra = [chunk(b"PLTE", &[1, 2, 3, 9, 8, 7]), chunk(b"tRNS", &[0])].concat();
        let p = Png {
            extra,
            ..png(2, 1, 3)
        };
        let image = decode(&encode(&p, |x, _| vec![x as u8])).unwrap();
        assert_eq!(
            (image.pixel(0, 0), image.pixel(1, 0)),
            ([255; 3], [9, 8, 7])
        );
        let outside = decode(&encode(&p, |_, _| vec![5])).unwrap_err();
        assert!(outside.contains("palette"));
    }

    #[test]
    fn unusable_files_are_errors() {
        let good = encode(&png(1, 1, 2), |_, _| vec![0, 0, 0]);
        assert!(decode(b"nope").unwrap_err().contains("not a PNG"));
        assert!(decode(SIGNATURE).unwrap_err().contains("IHDR"));
        let interlaced = Png {
            interlace: 1,
            ..png(1, 1, 2)
        };
        assert!(decode(&encode(&interlaced, |_, _| vec![0; 3]))
            .unwrap_err()
            .contains("interlaced"));
        assert!(decode(&encode(
            &Png {
                depth: 4,
                ..png(1, 1, 0)
            },
            |_, _| vec![0]
        ))
        .unwrap_err()
        .contains("bit depth 4"));
        for cut in SIGNATURE.len()..good.len() - 16 {
            assert!(decode(&good[..cut]).is_err(), "cut at {cut}");
        }
        let image = |raw: &[u8]| {
            let data = chunk(b"IDAT", &miniz_oxide::deflate::compress_to_vec_zlib(raw, 6));
            // The IHDR chunk: length, type, 13 bytes of header, CRC.
            let start = SIGNATURE.len() + 4 + 4 + 13 + 4;
            decode(&[&good[..start], &data, &chunk(b"IEND", &[])].concat())
        };
        assert!(image(&[0, 1, 2, 3]).is_ok());
        assert!(image(&[0, 1]).unwrap_err().contains("too short"));
        assert!(image(&[7, 1, 2, 3])
            .unwrap_err()
            .contains("bad PNG filter 7"));
        let mut huge = good.clone();
        huge[16..24].fill(0xff);
        assert!(decode(&huge).unwrap_err().contains("too large"));
    }
}
