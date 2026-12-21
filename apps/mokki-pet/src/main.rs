#![cfg_attr(any(target_os = "none", wp2_sim), no_main, cfg_attr(target_os = "none", no_std))]

#[cfg(not(any(target_os = "none", wp2_sim)))]
fn main() {}

#[cfg(any(target_os = "none", wp2_sim))]
mod device {
    use cmf_wp2_app::{Api, BUTTON, PAUSE, RESUME, TOUCH_DOWN, TOUCH_MOVE, TOUCH_UP};

    cmf_wp2_app::entry!(main);
    cmf_wp2_app::app_icon!();
    // This build is specifically for the round CMF Watch 3 Pro display.
    cmf_wp2_app::app_features!(0, cmf_wp2_app::MODEL_WP3);

    const BG: u16 = 0x0841;
    const WHITE: u16 = 0xFFFF;
    const FUR: u16 = 0xFFDF;
    const SHADE: u16 = 0xBDF7;
    const PINK: u16 = 0xF9B8;
    const DARK: u16 = 0x2104;
    const GOLD: u16 = 0xFEA0;
    const GREEN: u16 = 0x7F2C;
    const BLUE: u16 = 0x7DFF;
    const PANEL: u16 = 0x2125;

    // A compact pixel sprite: horns, floppy ears, fluffy cheeks and little feet.
    // H = horn, E = ear, P = pink ear/cheek, W = wool, S = wool shadow, D = eye.
    const MOKKI: [&str; 24] = [
        "........H....H........",
        "........HH..HH........",
        ".........H..H.........",
        "EEE..............EEE",
        "EEEE............EEEE",
        ".EEEE..........EEEE.",
        "...EEEE......EEEE...",
        ".....WWWWWWWWWW......",
        "...WWWWWWWWWWWWWW....",
        "..WWWWWWWWWWWWWWWW...",
        ".WWWWWWWWWWWWWWWWWW..",
        "WWWWSSWWWWWWWWSSWWWWWW",
        "WWWWSSWWWWWWWWSSWWWWWW",
        "WWWWWWWWWWWWWWWWWWWWWW",
        "..PPWWWWWWWWWWWWPP..",
        "...WWWWWWWWWWWWWW...",
        "....WWWWDDWWWWWW....",
        ".....WWWWWWWWWW.....",
        "......WWWWWWWW......",
        ".......WWWWWW.......",
        "......WW....WW......",
        ".....WWW....WWW.....",
        "....WWW......WWW....",
        "....WW........WW....",
    ];

    fn centered_text(api: &Api, y: i16, value: &str, color: u16) {
        let width = value.len() as i16 * 8;
        api.text((api.width as i16 - width) / 2, y, value, color);
    }

    fn draw_mokki(api: &Api, happy: bool) {
        let scale: i16 = 7;
        let left = api.width as i16 / 2 - 12 * scale;
        let top: i16 = 108;
        for (row, line) in MOKKI.iter().enumerate() {
            let row_left = api.width as i16 / 2 - (line.len() as i16 * scale) / 2;
            for (col, ch) in line.bytes().enumerate() {
                let color = match ch {
                    b'H' => GOLD,
                    b'E' => SHADE,
                    b'P' => PINK,
                    b'W' => FUR,
                    b'S' => SHADE,
                    b'D' => DARK,
                    _ => continue,
                };
                api.rect(
                    row_left + col as i16 * scale,
                    top + row as i16 * scale,
                    scale as u16,
                    scale as u16,
                    color,
                );
            }
        }
        // Eyes and nose are deliberately redrawn for a clear face at watch size.
        if happy {
            api.rect(left + 5 * scale, top + 12 * scale, 2 * scale as u16, scale as u16, DARK);
            api.rect(left + 17 * scale, top + 12 * scale, 2 * scale as u16, scale as u16, DARK);
        } else {
            api.rect(left + 6 * scale, top + 12 * scale, scale as u16, 2 * scale as u16, DARK);
            api.rect(left + 18 * scale, top + 12 * scale, scale as u16, 2 * scale as u16, DARK);
        }
        api.rect(left + 11 * scale, top + 15 * scale, 2 * scale as u16, scale as u16, PINK);
        if happy {
            api.rect(left + 3 * scale, top + 15 * scale, 3 * scale as u16, scale as u16, PINK);
            api.rect(left + 18 * scale, top + 15 * scale, 3 * scale as u16, scale as u16, PINK);
        }
    }

    fn draw(api: &Api, happy: bool, fed: bool) {
        let w = api.width;
        let h = api.height;
        api.rect(0, 0, w, h, BG);

        centered_text(api, 42, "MOKKI PET", GOLD);
        centered_text(api, 64, "your little buddy", WHITE);
        draw_mokki(api, happy);

        centered_text(api, 294, if happy { "HAPPY! <3" } else { "MOKKI IS HERE" }, if happy { GREEN } else { WHITE });
        centered_text(api, 319, if fed { "YUMMY! THANK YOU" } else { "SWIPE DOWN TO PET" }, if fed { PINK } else { SHADE });

        // One large, centered food button fits inside the circular safe area.
        let cx = w as i16 / 2;
        let by = h as i16 - 76;
        api.rect(cx - 65, by, 130, 42, BLUE);
        centered_text(api, by + 14, "GIVE FOOD", DARK);
        centered_text(api, h as i16 - 20, "TOUCH  |  BUTTON TO EXIT", SHADE);
        api.show();
    }

    fn main(api: &'static Api) -> i32 {
        let mut touch_start: Option<(i32, i32)> = None;
        let mut happy_until: u32 = 0;
        let mut fed_until: u32 = 0;
        draw(api, false, false);

        loop {
            let Some(event) = api.event(100) else {
                let now = api.now();
                draw(api, happy_until.wrapping_sub(now) as i32 > 0, fed_until.wrapping_sub(now) as i32 > 0);
                continue;
            };

            match event.kind {
                BUTTON => return 0,
                TOUCH_DOWN => {
                    touch_start = Some((event.x as i32, event.y as i32));
                }
                TOUCH_MOVE | TOUCH_UP => {
                    if let Some((sx, sy)) = touch_start {
                        let x = event.x as i32;
                        let y = event.y as i32;
                        let dx = (x - sx).abs();
                        let dy = y - sy;
                        if dy > 55 && dy > dx / 2 && sy < 300 {
                            happy_until = api.now().wrapping_add(2200);
                            fed_until = 0;
                            touch_start = None;
                        } else if event.kind == TOUCH_UP {
                            let w = api.width as i32;
                            let h = api.height as i32;
                            if dx < 28 && (x - w / 2).abs() < 82 && y > h - 100 {
                                fed_until = api.now().wrapping_add(2600);
                                happy_until = api.now().wrapping_add(1200);
                            }
                            touch_start = None;
                        }
                    }
                }
                PAUSE => {}
                RESUME => {}
                _ => {}
            }
            let now = api.now();
            draw(api, happy_until.wrapping_sub(now) as i32 > 0, fed_until.wrapping_sub(now) as i32 > 0);
        }
    }
}
