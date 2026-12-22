#![cfg_attr(any(target_os = "none", wp2_sim), no_main, cfg_attr(target_os = "none", no_std))]

#[cfg(any(target_os = "none", wp2_sim))]
mod sprites;
#[cfg(not(any(target_os = "none", wp2_sim)))]
fn main() {}

#[cfg(any(target_os = "none", wp2_sim))]
mod device {
    use crate::sprites::{DATA, PALETTE};
    use cmf_wp2_app::{Api, BUTTON, PAUSE, RESUME};

    cmf_wp2_app::entry!(main);
    cmf_wp2_app::app_icon!();
    cmf_wp2_app::app_features!(0, cmf_wp2_app::MODEL_WP3);

    const BLACK: u16 = 0x0000;
    const FRAME_WIDTH: usize = 48;
    const FRAME_HEIGHT: usize = 48;
    const FRAME_BYTES: usize = FRAME_WIDTH * FRAME_HEIGHT / 2;
    const IDLE_FRAMES: usize = 8;
    const LOOK_FRAMES: usize = 8;
    const FRAME_COUNT: usize = IDLE_FRAMES + LOOK_FRAMES;
    const FRAME_INTERVAL_MS: u32 = 220;
    const LOOK_INTERVAL_MS: u32 = 6_000;

    fn reached(now: u32, deadline: u32) -> bool {
        now.wrapping_sub(deadline) < 0x8000_0000
    }

    fn sprite_pixel(frame: usize, pixel: usize) -> u8 {
        let byte = DATA[frame * FRAME_BYTES + pixel / 2];
        if pixel & 1 == 0 { byte >> 4 } else { byte & 15 }
    }

    fn draw_mokki(api: &Api, frame: usize) {
        // 48x48 pixel-art canvas at 8x scale, centered on the round display.
        let scale = 8i16;
        let draw_width = FRAME_WIDTH as i16 * scale;
        let draw_height = FRAME_HEIGHT as i16 * scale;
        let x0 = (api.width as i16 - draw_width) / 2;
        let y0 = (api.height as i16 - draw_height) / 2;
        let frame = frame % FRAME_COUNT;

        for y in 0..FRAME_HEIGHT {
            let mut x = 0usize;
            while x < FRAME_WIDTH {
                let color_index = sprite_pixel(frame, y * FRAME_WIDTH + x);
                if color_index == 0 {
                    x += 1;
                    continue;
                }
                let run_start = x;
                x += 1;
                while x < FRAME_WIDTH && sprite_pixel(frame, y * FRAME_WIDTH + x) == color_index {
                    x += 1;
                }
                api.rect(
                    x0 + run_start as i16 * scale,
                    y0 + y as i16 * scale,
                    (x - run_start) as u16 * scale as u16,
                    scale as u16,
                    PALETTE[color_index as usize],
                );
            }
        }
    }

    fn draw(api: &Api, frame: usize) {
        // Deliberately no menus, buttons, gauges, labels, or old background artwork.
        api.rect(0, 0, api.width, api.height, BLACK);
        draw_mokki(api, frame);
        api.show();
    }

    fn main(api: &'static Api) -> i32 {
        let mut frame = 0usize;
        let mut look_index = 0usize;
        let mut looking = false;
        let mut paused = false;
        let mut now = api.now();
        let mut next_frame = now.wrapping_add(FRAME_INTERVAL_MS);
        let mut next_look = now.wrapping_add(LOOK_INTERVAL_MS);
        api.touch_moves(false);
        draw(api, frame);

        loop {
            now = api.now();
            if !paused && reached(now, next_frame) {
                if looking {
                    look_index += 1;
                    if look_index >= LOOK_FRAMES {
                        looking = false;
                        frame = 0;
                        next_look = now.wrapping_add(LOOK_INTERVAL_MS);
                    } else {
                        frame = IDLE_FRAMES + look_index;
                    }
                } else if reached(now, next_look) {
                    looking = true;
                    look_index = 0;
                    frame = IDLE_FRAMES;
                } else {
                    frame = (frame + 1) % IDLE_FRAMES;
                }
                next_frame = now.wrapping_add(FRAME_INTERVAL_MS);
                draw(api, frame);
            }

            match api.event(30) {
                None => {}
                Some(event) => match event.kind {
                    BUTTON => return 0,
                    PAUSE => paused = true,
                    RESUME => {
                        paused = false;
                        next_frame = api.now().wrapping_add(FRAME_INTERVAL_MS);
                        draw(api, frame);
                    }
                    _ => {}
                },
            }
        }
    }
}
