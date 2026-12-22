#![cfg_attr(any(target_os = "none", wp2_sim), no_main, cfg_attr(target_os = "none", no_std))]
#[cfg(any(target_os = "none", wp2_sim))] mod sprites;
#[cfg(not(any(target_os = "none", wp2_sim)))] fn main() {}

#[cfg(any(target_os = "none", wp2_sim))]
mod device {
    use crate::sprites::{DATA, PALETTE};
    use cmf_wp2_app::{Api, BUTTON, PAUSE, RESUME};

    cmf_wp2_app::entry!(main);
    cmf_wp2_app::app_icon!();
    cmf_wp2_app::app_features!(0, cmf_wp2_app::MODEL_WP3);

    const BLACK: u16 = 0;
    const FRAME_WIDTH: usize = 48;
    const FRAME_HEIGHT: usize = 48;
    const FRAME_BYTES: usize = FRAME_WIDTH * FRAME_HEIGHT;
    const IDLE_FRAMES: usize = 8;
    const LOOK_FRAMES: usize = 8;
    const FRAME_COUNT: usize = IDLE_FRAMES + LOOK_FRAMES;

    // Slow, relaxed timing. Head turns happen only after a full breathing cycle.
    const IDLE_FRAME_MS: u32 = 700;
    const IDLE_PAUSE_MS: u32 = 1800;
    const LOOK_FRAME_MS: u32 = 700;
    const LOOK_DELAY_MIN_MS: u32 = 3000;
    const LOOK_DELAY_MAX_MS: u32 = 5000;

    fn reached(now: u32, deadline: u32) -> bool {
        now.wrapping_sub(deadline) < 0x8000_0000
    }

    fn next_random(state: &mut u32) -> u32 {
        let mut x = *state;
        if x == 0 { x = 0xA341_316C; }
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        *state = x;
        x
    }

    fn random_between(state: &mut u32, min: u32, max: u32) -> u32 {
        min + (next_random(state) % (max - min + 1))
    }

    fn sprite_pixel(frame: usize, pixel: usize) -> u8 {
        DATA[frame * FRAME_BYTES + pixel]
    }

    fn draw_mokki(api: &Api, frame: usize) {
        let scale = 7i16;
        let width = FRAME_WIDTH as i16 * scale;
        let height = FRAME_HEIGHT as i16 * scale;
        let x0 = (api.width as i16 - width) / 2;
        let y0 = (api.height as i16 - height) / 2;
        let frame = frame % FRAME_COUNT;

        for y in 0..FRAME_HEIGHT {
            let mut x = 0usize;
            while x < FRAME_WIDTH {
                let colour = sprite_pixel(frame, y * FRAME_WIDTH + x) as usize;
                if colour == 0 {
                    x += 1;
                    continue;
                }
                let start = x;
                x += 1;
                while x < FRAME_WIDTH && sprite_pixel(frame, y * FRAME_WIDTH + x) as usize == colour {
                    x += 1;
                }
                api.rect(
                    x0 + start as i16 * scale,
                    y0 + y as i16 * scale,
                    ((x - start) as i16 * scale) as u16,
                    scale as u16,
                    PALETTE[colour],
                );
            }
        }
    }

    fn draw(api: &Api, frame: usize) {
        api.rect(0, 0, api.width, api.height, BLACK);
        draw_mokki(api, frame);
        api.show();
    }

    fn main(api: &'static Api) -> i32 {
        let mut now = api.now();
        let mut rng = now ^ 0x9E37_79B9;
        let mut frame = 0usize;
        let mut look_index = 0usize;
        // 0 = breathing, 1 = quiet pause, 2 = slow head-look animation.
        let mut state = 0u8;
        let mut paused = false;
        let mut next_frame = now.wrapping_add(IDLE_FRAME_MS);
        let mut next_look = 0u32;

        api.touch_moves(false);
        draw(api, frame);

        loop {
            now = api.now();

            if !paused && reached(now, next_frame) {
                match state {
                    0 => {
                        if frame + 1 < IDLE_FRAMES {
                            frame += 1;
                            next_frame = now.wrapping_add(IDLE_FRAME_MS);
                        } else {
                            // Hold the final breathing pose, then wait a random interval.
                            state = 1;
                            frame = IDLE_FRAMES - 1;
                            next_frame = now.wrapping_add(IDLE_PAUSE_MS);
                            next_look = next_frame.wrapping_add(
                                random_between(&mut rng, LOOK_DELAY_MIN_MS, LOOK_DELAY_MAX_MS)
                            );
                        }
                    }
                    1 => {
                        if reached(now, next_look) {
                            state = 2;
                            look_index = 0;
                            frame = IDLE_FRAMES;
                            next_frame = now.wrapping_add(LOOK_FRAME_MS);
                        } else {
                            state = 0;
                            frame = 0;
                            next_frame = now.wrapping_add(IDLE_FRAME_MS);
                        }
                    }
                    _ => {
                        if look_index + 1 < LOOK_FRAMES {
                            look_index += 1;
                            frame = IDLE_FRAMES + look_index;
                            next_frame = now.wrapping_add(LOOK_FRAME_MS);
                        } else {
                            // Return to breathing and start a fresh idle cycle.
                            state = 0;
                            frame = 0;
                            next_frame = now.wrapping_add(IDLE_FRAME_MS);
                        }
                    }
                }
                draw(api, frame);
            }

            match api.event(30) {
                None => {}
                Some(event) => match event.kind {
                    BUTTON => return 0,
                    PAUSE => paused = true,
                    RESUME => {
                        paused = false;
                        next_frame = api.now().wrapping_add(IDLE_FRAME_MS);
                        draw(api, frame);
                    }
                    _ => {}
                }
            }
        }
    }
}
