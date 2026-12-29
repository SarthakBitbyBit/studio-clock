use flate2::{write::ZlibEncoder, Compression};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

fn build_crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
}

fn crc32(table: &[u32; 256], data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc = table[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

fn push_chunk(out: &mut Vec<u8>, crc_table: &[u32; 256], kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);

    let mut crc_input = Vec::with_capacity(4 + data.len());
    crc_input.extend_from_slice(kind);
    crc_input.extend_from_slice(data);
    out.extend_from_slice(&crc32(crc_table, &crc_input).to_be_bytes());
}

fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let crc_table = build_crc_table();
    let mut out = Vec::new();
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8; // bit depth
    ihdr[9] = 6; // RGBA
    ihdr[10] = 0; // compression
    ihdr[11] = 0; // filter
    ihdr[12] = 0; // interlace
    push_chunk(&mut out, &crc_table, b"IHDR", &ihdr);

    let stride = (width * 4) as usize;
    let mut raw = Vec::with_capacity((stride + 1) * height as usize);
    for y in 0..height as usize {
        raw.push(0); // filter type None
        let start = y * stride;
        raw.extend_from_slice(&rgba[start..start + stride]);
    }

    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(&raw).expect("zlib write failed");
    let compressed = encoder.finish().expect("zlib finish failed");
    push_chunk(&mut out, &crc_table, b"IDAT", &compressed);
    push_chunk(&mut out, &crc_table, b"IEND", &[]);
    out
}

#[inline]
fn clamp01(v: f64) -> f64 {
    if v < 0.0 {
        0.0
    } else if v > 1.0 {
        1.0
    } else {
        v
    }
}

#[inline]
fn rounded_rect_sdf(px: f64, py: f64, cx: f64, cy: f64, hw: f64, hh: f64, r: f64) -> f64 {
    let qx = (px - cx).abs() - (hw - r);
    let qy = (py - cy).abs() - (hh - r);
    let outside = qx.max(0.0).hypot(qy.max(0.0));
    let inside = qx.max(qy).min(0.0);
    outside + inside - r
}

#[inline]
fn segment_dist(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let h = clamp01((pax * bax + pay * bay) / (bax * bax + bay * bay));
    (pax - bax * h).hypot(pay - bay * h)
}

#[inline]
fn blend(dst: &mut [f64; 3], r: f64, g: f64, b: f64, a: f64) {
    let alpha = clamp01(a);
    if alpha <= 0.0 {
        return;
    }
    let inv = 1.0 - alpha;
    dst[0] = dst[0] * inv + r * alpha;
    dst[1] = dst[1] * inv + g * alpha;
    dst[2] = dst[2] * inv + b * alpha;
}

fn render_icon(size: u32) -> Vec<u8> {
    let s = size as f64;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let samples = 3usize;
    let inv_samples = 1.0 / samples as f64;
    let aa = 1.2 / s;

    let start_angle = -std::f64::consts::FRAC_PI_2;
    let sweep = 250.0_f64.to_radians();
    let end_angle = start_angle + sweep;
    let ring_r = 0.258;
    let ring_half = 0.0255;
    let start_x = 0.5 + start_angle.cos() * ring_r;
    let start_y = 0.5 + start_angle.sin() * ring_r;
    let end_x = 0.5 + end_angle.cos() * ring_r;
    let end_y = 0.5 + end_angle.sin() * ring_r;
    let two_pi = std::f64::consts::TAU;

    for y in 0..size {
        for x in 0..size {
            let mut acc = [0.0f64; 3];

            for sy in 0..samples {
                let ny = (y as f64 + (sy as f64 + 0.5) * inv_samples) / s;
                for sx in 0..samples {
                    let nx = (x as f64 + (sx as f64 + 0.5) * inv_samples) / s;
                    let mut out = [6.0, 6.0, 8.0]; // OLED #060608

                    let card_d = rounded_rect_sdf(nx, ny, 0.5, 0.5, 0.422, 0.422, 0.105);
                    if card_d < aa {
                        let card_a = clamp01(0.5 - card_d / aa);
                        let t = clamp01((ny - 0.078) / 0.844);
                        let cr = 30.0 * (1.0 - t) + 20.0 * t;
                        let cg = 30.0 * (1.0 - t) + 20.0 * t;
                        let cb = 34.0 * (1.0 - t) + 23.0 * t;
                        blend(&mut out, cr, cg, cb, card_a);
                    }

                    let border_d = card_d.abs() - 0.004;
                    if border_d < aa {
                        let edge_alpha = if ny < 0.32 { 0.13 } else { 0.075 };
                        blend(&mut out, 255.0, 255.0, 255.0, clamp01(0.5 - border_d / aa) * edge_alpha);
                    }

                    let dist_center = (nx - 0.5).hypot(ny - 0.5);
                    let track_d = (dist_center - ring_r).abs() - ring_half;
                    if track_d < aa {
                        blend(&mut out, 44.0, 44.0, 48.0, clamp01(0.5 - track_d / aa));
                    }

                    let mut angle = (ny - 0.5).atan2(nx - 0.5) - start_angle;
                    while angle < 0.0 {
                        angle += two_pi;
                    }
                    while angle >= two_pi {
                        angle -= two_pi;
                    }

                    let arc_d = if angle <= sweep {
                        (dist_center - ring_r).abs() - ring_half
                    } else {
                        let d_start = (nx - start_x).hypot(ny - start_y) - ring_half;
                        let d_end = (nx - end_x).hypot(ny - end_y) - ring_half;
                        d_start.min(d_end)
                    };
                    if arc_d < aa {
                        blend(&mut out, 255.0, 255.0, 255.0, clamp01(0.5 - arc_d / aa));
                    }

                    let sec_d = segment_dist(nx, ny, 0.5, 0.5, 0.609, 0.563) - 0.0155;
                    if sec_d < aa {
                        blend(&mut out, 142.0, 142.0, 147.0, clamp01(0.5 - sec_d / aa));
                    }

                    let main_d = segment_dist(nx, ny, 0.5, 0.5, 0.5, 0.359) - 0.0175;
                    if main_d < aa {
                        blend(&mut out, 255.0, 255.0, 255.0, clamp01(0.5 - main_d / aa));
                    }

                    let hub_d = dist_center - 0.031;
                    if hub_d < aa {
                        blend(&mut out, 255.0, 255.0, 255.0, clamp01(0.5 - hub_d / aa));
                    }

                    acc[0] += out[0];
                    acc[1] += out[1];
                    acc[2] += out[2];
                }
            }

            let denom = (samples * samples) as f64;
            let idx = ((y * size + x) * 4) as usize;
            rgba[idx] = (acc[0] / denom).round().clamp(0.0, 255.0) as u8;
            rgba[idx + 1] = (acc[1] / denom).round().clamp(0.0, 255.0) as u8;
            rgba[idx + 2] = (acc[2] / denom).round().clamp(0.0, 255.0) as u8;
            rgba[idx + 3] = 255;
        }
    }

    encode_png(size, size, &rgba)
}

fn main() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let public_dir = manifest_dir.join("..").join("..").join("public");
    fs::create_dir_all(&public_dir).expect("failed to create public directory");

    for size in [192u32, 512u32] {
        let path = public_dir.join(format!("pwa-{size}x{size}.png"));
        let png = render_icon(size);
        fs::write(&path, &png).expect("failed to write icon png");
        println!("Generated {} ({} bytes)", path.display(), png.len());
    }
}
