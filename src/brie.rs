use ratatui::{style::Color, Frame};

pub const LOGO: [&str; 5] = [
    " ###  #      ###   ###  #  #   #####   ###   ####  #####",
    "#     #     #   # #     # #      #    #   # #      #    ",
    "#     #     ##### #     ##       #    #   #  ###   #### ",
    "#     #     #   # #     # #      #    #   #     #  #    ",
    " ###  ##### #   #  ###  #  #     #     ###  ####   #####",
];

fn sample(x: f32, h: f32, (s, c): (f32, f32)) -> (u8, char) {
    let mut y = -0.78;
    while y < 0.78 {
        let u = x * c + y * s + 0.613;
        let v = -x * s + y * c;
        let r = u * u + v * v;
        let side = u * 0.50 - v.abs() * 0.866;
        let z = (h - y * 0.475) / 0.88;
        let edge = 0.185 - z.abs();
        if r <= 1.0 && side >= 0.0 && edge >= 0.0 {
            let grain = (u * 44.0 + v * 7.0).sin() * (v * 32.0 + u * 13.0).cos();
            if edge < 0.006 && z > 0.0 {
                if side < 0.022 || r > 0.98 * 0.98 {
                    return (230, '@');
                }
                return if grain > 0.46 {
                    (231, '#')
                } else if grain < -0.57 {
                    (223, '+')
                } else {
                    (230, '%')
                };
            }
            if edge < 0.034 || r > 0.995 * 0.995 {
                if side < 0.01 && edge > 0.01 && edge < 0.032 {
                    return (223, '=');
                }
                let n = -(s * u + c * v);
                return if n > 0.6 {
                    (187, '#')
                } else if n > 0.28 {
                    (180, '+')
                } else {
                    (137, '=')
                };
            }
            let light = v.signum() * s;
            let ripple = (u * 19.0 + z * 30.0).sin() * (v * 40.0 + z * 6.0).cos();
            return if light > 0.0 {
                if ripple > 0.74 {
                    (222, '+')
                } else {
                    (221, '=')
                }
            } else if ripple > 0.55 {
                (215, '=')
            } else {
                (214, '-')
            };
        }
        y += 0.005;
    }
    if (x / 0.56).powi(2) + ((h + 0.478) / 0.038).powi(2) < 1.0 {
        (240, '.')
    } else {
        (0, ' ')
    }
}

pub fn draw(frame: &mut Frame, top: u16, height: u16, angle: f32) {
    let scale = height as f32 / 1.075;
    let left = (frame.area().width - 40) / 2;
    let rotation = angle.sin_cos();
    let buffer = frame.buffer_mut();
    for row in 0..height {
        for col in 0..40 {
            let (tone, glyph) = sample(
                (col as f32 - 19.5) / (scale * 2.3),
                ((height as f32 - 1.0) / 2.0 - row as f32) / scale,
                rotation,
            );
            if glyph != ' ' {
                buffer[(left + col, top + row)]
                    .set_char(glyph)
                    .set_fg(Color::Indexed(tone));
            }
        }
    }
}
