#![cfg_attr(any(target_os = "none", wp2_sim), no_main, cfg_attr(target_os = "none", no_std))]

#[cfg(not(any(target_os = "none", wp2_sim)))]
fn main() {}

#[cfg(any(target_os = "none", wp2_sim))]
mod device {
    use cmf_wp2_app::{Api, BUTTON, CROWN, PAUSE, RESUME, TOUCH_DOWN};

    cmf_wp2_app::entry!(main);
    cmf_wp2_app::app_icon!();

    const BG: u16 = 0x1082;
    const PANEL: u16 = 0x2125;
    const WHITE: u16 = 0xFFFF;
    const FUR: u16 = 0xFFDF;
    const SHADE: u16 = 0xBDF7;
    const PINK: u16 = 0xF9B8;
    const DARK: u16 = 0x2104;
    const GOLD: u16 = 0xFEA0;
    const GREEN: u16 = 0x7F2C;
    const BLUE: u16 = 0x7DFF;

    // 16x16 pixel Mokki. W = wool, S = shadow, P = pink, D = dark details.
    const MOKKI: [&str; 16] = [
        "....W......W....",
        "...WW......WW...",
        "..WWW......WWW..",
        ".WWWW......WWWW.",
        ".WWWWWWWWWWWWWW.",
        "WWWWSSWWWWSSWWWW",
        "WWWWSSWWWWSSWWWW",
        "WWWWWWWWWWWWWWWW",
        "WWWPPWWWWWWPPWWW",
        ".WWWWWWDDWWWWWW.",
        "..WWWWWWWWWWWW..",
        "...WWWWWWWWWW...",
        "....WWWWWWWW....",
        ".....WWWWWW.....",
        "......WWWW......",
        ".......WW.......",
    ];

    fn draw_mokki(api: &Api, x: i16, y: i16, scale: i16) {
        for (row, line) in MOKKI.iter().enumerate() {
            for (col, ch) in line.bytes().enumerate() {
                let color = match ch {
                    b'W' => FUR,
                    b'S' => SHADE,
                    b'P' => PINK,
                    b'D' => DARK,
                    _ => continue,
                };
                api.rect(
                    x + col as i16 * scale,
                    y + row as i16 * scale,
                    scale as u16,
                    scale as u16,
                    color,
                );
            }
        }
        // Eyes and tiny nose, drawn separately so the face reads clearly.
        api.rect(x + 5 * scale, y + 6 * scale, scale as u16, scale as u16, DARK);
        api.rect(x + 10 * scale, y + 6 * scale, scale as u16, scale as u16, DARK);
        api.rect(x + 7 * scale, y + 9 * scale, (scale * 2) as u16, scale as u16, PINK);
    }

    fn draw(api: &Api, happy: bool, hungry: bool, selected: u8) {
        let w = api.width as i16;
        let h = api.height as i16;
        api.rect(0, 0, api.width, api.height, BG);

        api.text(18, 28, "MOKKI PET", GOLD);
        api.text(18, 52, "your little buddy", WHITE);

        let scale = if w < 300 { 9 } else { 12 };
        let sprite_w = 16 * scale;
        let x = (w - sprite_w) / 2;
        let y = (h / 2) - (sprite_w / 2) - 8;
        draw_mokki(api, x, y, scale);

        let mood = if happy { "MOOD: HAPPY!" } else { "MOOD: OKAY" };
        let food = if hungry { "TUMMY: HUNGRY" } else { "TUMMY: FULL" };
        api.text(18, h / 2 + sprite_w / 2 + 12, mood, if happy { GREEN } else { WHITE });
        api.text(18, h / 2 + sprite_w / 2 + 34, food, if hungry { PINK } else { WHITE });

        let button_y = h - 72;
        let button_w = (w - 54) / 2;
        let pet_x = 18;
        let food_x = pet_x + button_w + 18;
        api.rect(pet_x, button_y, button_w as u16, 48, if selected == 0 { BLUE } else { PANEL });
        api.rect(food_x, button_y, button_w as u16, 48, if selected == 1 { GOLD } else { PANEL });
        api.text(pet_x + 18, button_y + 17, "PET", WHITE);
        api.text(food_x + 18, button_y + 17, "FOOD", DARK);
        api.text(18, h - 12, "Tap a button  |  Crown to choose", SHADE);
        api.show();
    }

    fn main(api: &'static Api) -> i32 {
        let mut happy = false;
        let mut hungry = true;
        let mut selected: u8 = 0;
        draw(api, happy, hungry, selected);

        loop {
            let Some(event) = api.event(u32::MAX) else { continue };
            match event.kind {
                BUTTON => return 0,
                CROWN if event.delta != 0 => {
                    selected = if event.delta > 0 { 1 } else { 0 };
                }
                TOUCH_DOWN => {
                    let h = api.height as i16;
                    if event.y >= h - 90 {
                        let w = api.width as i16;
                        if event.x < w / 2 {
                            happy = true;
                        } else {
                            hungry = false;
                            happy = false;
                        }
                    }
                }
                PAUSE => {}
                RESUME => {}
                _ => {}
            }
            draw(api, happy, hungry, selected);
        }
    }
}
