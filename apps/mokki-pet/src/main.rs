#![cfg_attr(any(target_os = "none", wp2_sim), no_main, cfg_attr(target_os = "none", no_std))]

#[cfg(any(target_os = "none", wp2_sim))]
mod sprites;

#[cfg(not(any(target_os = "none", wp2_sim)))]
fn main() {}

#[cfg(any(target_os = "none", wp2_sim))]
mod device {
    use crate::sprites::{DATA, PALETTE};
    use cmf_wp2_app::{Api, BUTTON, PAUSE, RESUME, TOUCH_DOWN, TOUCH_MOVE, TOUCH_UP};

    cmf_wp2_app::entry!(main);
    cmf_wp2_app::app_icon!();
    cmf_wp2_app::app_features!(0, cmf_wp2_app::MODEL_WP3);

    const BG: u16 = 0x0841;
    const WHITE: u16 = 0xFFFF;
    const MUTED: u16 = 0xBDF7;
    const PINK: u16 = 0xF9B8;
    const GOLD: u16 = 0xFEA0;
    const GREEN: u16 = 0x7F2C;
    const BLUE: u16 = 0x7DFF;
    const PANEL: u16 = 0x2125;
    const SPRITE_W: i16 = 48;
    const FRAME_BYTES: usize = 1152;
    const ANIMATION: [u8; 20] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19];

    fn sprite_pixel(frame: usize, pixel: usize) -> u8 {
        let packed = DATA[frame * FRAME_BYTES + pixel / 2];
        if pixel & 1 == 0 { packed >> 4 } else { packed & 0x0F }
    }

    fn draw_mokki(api: &Api, frame: usize, x: i16, y: i16, scale: i16) {
        for row in 0..48usize {
            let mut col = 0usize;
            while col < 48 {
                let color = sprite_pixel(frame, row * 48 + col);
                if color == 0 { col += 1; continue; }
                let start = col;
                col += 1;
                while col < 48 && sprite_pixel(frame, row * 64 + col) == color { col += 1; }
                api.rect(x + start as i16 * scale, y + row as i16 * scale,
                    ((col - start) as i16 * scale) as u16, scale as u16, PALETTE[color as usize]);
            }
        }
    }

    fn centered_text(api: &Api, y: i16, value: &str, color: u16) {
        let width = value.len() as i16 * 8;
        api.text((api.width as i16 - width) / 2, y, value, color);
    }

    fn draw(api: &Api, frame: usize, happy: bool, hungry: bool) {
        let w = api.width as i16;
        let h = api.height as i16;
        api.rect(0, 0, api.width, api.height, BG);
        let center = w / 2;
        centered_text(api, 36, "MOKKI PET", GOLD);
        centered_text(api, 58, "your little buddy", WHITE);
        let scale = if w < 390 { 2 } else { 3 };
        let sprite_size = SPRITE_W * scale;
        let sprite_x = center - sprite_size / 2;
        let sprite_y = h / 2 - 126;
        draw_mokki(api, frame, sprite_x, sprite_y, scale);
        centered_text(api, sprite_y + sprite_size + 10, if happy { "MOOD: HAPPY!" } else { "MOOD: CALM" }, if happy { GREEN } else { WHITE });
        centered_text(api, sprite_y + sprite_size + 31, if hungry { "TUMMY: HUNGRY" } else { "TUMMY: FULL" }, if hungry { PINK } else { MUTED });
        let button_y = h - 138;
        let button_w = 136i16;
        let pet_x = center - 150;
        let food_x = center + 14;
        api.rect(pet_x, button_y, button_w as u16, 48, PANEL);
        api.rect(food_x, button_y, button_w as u16, 48, GOLD);
        api.text(pet_x + 45, button_y + 17, "PET", WHITE);
        api.text(food_x + 43, button_y + 17, "FOOD", BG);
        centered_text(api, h - 57, "SWIPE DOWN TO PET", MUTED);
        api.show();
    }

    fn pet_animation(api: &'static Api, hungry: bool) -> bool {
        for frame in ANIMATION {
            draw(api, frame as usize, frame >= 7, hungry);
            if let Some(event) = api.event(95) {
                if event.kind == BUTTON { return true; }
                if event.kind == PAUSE { return false; }
            }
        }
        false
    }

    fn main(api: &'static Api) -> i32 {
        let mut happy = false;
        let mut hungry = true;
        let mut touch_start: Option<(i16, i16)> = None;
        let mut paused = false;
        api.touch_moves(true);
        draw(api, 0, happy, hungry);
        loop {
            let Some(event) = api.event(u32::MAX) else { continue };
            match event.kind {
                BUTTON => return 0,
                PAUSE => { touch_start = None; paused = true; }
                RESUME => { touch_start = None; paused = false; draw(api, if happy { 19 } else { 0 }, happy, hungry); }
                _ if paused => {}
                TOUCH_DOWN => touch_start = Some((event.x, event.y)),
                TOUCH_MOVE => {},
                TOUCH_UP => {
                    if let Some((sx, sy)) = touch_start.take() {
                        let dx = (i32::from(event.x) - i32::from(sx)).abs();
                        let dy = i32::from(event.y) - i32::from(sy);
                        if dy > 34 && dy > dx * 2 {
                            if pet_animation(api, hungry) { return 0; }
                            happy = true;
                        } else if dx < 18 && dy.abs() < 18 {
                            let cx = api.width as i16 / 2;
                            let by = api.height as i16 - 138;
                            let ex = event.x;
                            let ey = event.y;
                            let pet_x = cx - 150;
                            let food_x = cx + 14;
                            if ey >= by && ey <= by + 48 {
                                if ex >= pet_x && ex <= pet_x + 136 {
                                    if pet_animation(api, hungry) { return 0; }
                                    happy = true;
                                } else if ex >= food_x && ex <= food_x + 136 {
                                    hungry = false;
                                    happy = true;
                                }
                            }
                        }
                    }
                    draw(api, if happy { 19 } else { 0 }, happy, hungry);
                }
                _ => {}
            }
        }
    }
}
