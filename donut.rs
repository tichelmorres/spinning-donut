use std::f32::consts::PI;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

fn main() -> io::Result<()> {
    let width: usize = 138;
    let height: usize = 30;
    let size = width * height;

    let background: u8 = b' ';
    let mut z_buffer = vec![0.0f32; size];
    let mut buffer = vec![background; size];

    let shades = b"ME567912BSFH";

    let r1: f32 = 5.0;
    let r2: f32 = 20.0;

    let distance_from_camera: f32 = 90.0;
    let k: f32 = 40.0;

    let mut a: f32 = 0.0;
    let mut b: f32 = 0.0;

    let theta_step: f32 = 0.07;
    let phi_step: f32 = 0.02;

    let lx: f32 = 0.0;
    let ly: f32 = 1.0;
    let lz: f32 = -1.0;

    print!("\x1b[2J");
    io::stdout().flush()?;

    loop {
        buffer.fill(background);
        z_buffer.fill(0.0);

        let cos_a = a.cos();
        let sin_a = a.sin();
        let cos_b = b.cos();
        let sin_b = b.sin();

        let mut theta = 0.0_f32;
        while theta < 2.0 * PI {
            let cos_theta = theta.cos();
            let sin_theta = theta.sin();

            let mut phi = 0.0_f32;
            while phi < 2.0 * PI {
                let cos_phi = phi.cos();
                let sin_phi = phi.sin();

                let circle_x = r2 + r1 * cos_theta;
                let x0 = circle_x * cos_phi;
                let y0 = circle_x * sin_phi;
                let z0 = r1 * sin_theta;

                let y1 = y0 * cos_a - z0 * sin_a;
                let z1 = y0 * sin_a + z0 * cos_a;
                let x1 = x0;

                let x2 = x1 * cos_b - y1 * sin_b;
                let y2 = x1 * sin_b + y1 * cos_b;
                let z2 = z1;

                let z = z2 + distance_from_camera;
                let ooz = 1.0_f32 / z;

                let char_aspect: f32 = 2.0;
                let xp_f = (width as f32 / 2.0) + k * ooz * x2 * char_aspect;
                let yp_f = (height as f32 / 2.0) - k * ooz * y2;

                let xp = xp_f as isize;
                let yp = yp_f as isize;

                if xp >= 0 && xp < width as isize && yp >= 0 && yp < height as isize {
                    let idx = xp as usize + (yp as usize) * width;

                    if ooz > z_buffer[idx] {
                        let nx0 = cos_theta * cos_phi;
                        let ny0 = cos_theta * sin_phi;
                        let nz0 = sin_theta;

                        let ny1 = ny0 * cos_a - nz0 * sin_a;
                        let nz1 = ny0 * sin_a + nz0 * cos_a;
                        let nx1 = nx0;

                        let nx2 = nx1 * cos_b - ny1 * sin_b;
                        let ny2 = nx1 * sin_b + ny1 * cos_b;
                        let nz2 = nz1;

                        let mut lum = nx2 * lx + ny2 * ly + nz2 * lz;
                        lum = (lum + 1.0) * 0.5;
                        if lum < 0.0 {
                            lum = 0.0;
                        } else if lum > 1.0 {
                            lum = 1.0;
                        }

                        let shade_idx = (lum * (shades.len() - 1) as f32).round() as usize;
                        buffer[idx] = shades[shade_idx];
                        z_buffer[idx] = ooz;
                    }
                }

                phi += phi_step;
            }
            theta += theta_step;
        }

        print!("\x1b[H");
        io::stdout().flush()?;

        let mut frame_bytes = Vec::with_capacity(size + height);
        for row in 0..height {
            let base = row * width;
            frame_bytes.extend_from_slice(&buffer[base..base + width]);
            frame_bytes.push(b'\n');
        }

        io::stdout().write_all(&frame_bytes)?;
        io::stdout().flush()?;

        a += 0.08;
        b += 0.03;

        thread::sleep(Duration::from_millis(30));
    }
}
