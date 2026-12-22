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
    const FRAME_WIDTH: usize = 64;
    const FRAME_HEIGHT: usize = 64;
    const FRAME_BYTES: usize = FRAME_WIDTH * FRAME_HEIGHT / 2;
    // The packed asset stores the 8 breathing frames first, then 8 look frames.
    const IDLE_FRAMES: usize = 8;
    const LOOK_FRAMES: usize = 8;
    const FRAME_COUNT: usize = IDLE_FRAMES + LOOK_FRAMES;

    // Calm idle: slow breathing frames, followed by a quiet still pause.
    const IDLE_FRAME_MS: u32 = 900;
    const IDLE_PAUSE_MS: u32 = 2_500;
    // Head movement is deliberately slower than the breathing animation.
    const LOOK_FRAME_MS: u32 = 950;
    // Random wait after each breathing cycle before the next look event.
    const LOOK_DELAY_MIN_MS: u32 = 3_000;
    const LOOK_DELAY_MAX_MS: u32 = 5_000;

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
        let byte = DATA[frame * FRAME_BYTES + pixel / 2];
        if pixel & 1 == 0 { byte >> 4 } else { byte & 15 }
    }

    fn draw_mokki(api: &Api, frame: usize) {
        // Nearest-neighbour enlargement keeps the supplied pixel-art crisp.
        let scale = 6i16;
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
        api.rect(0, 0, api.width, api.height, BLACK);
        draw_mokki(api, frame);
        api.show();
    }

    fn main(api: &'static Api) -> i32 {
        let mut now = api.now();
        let mut rng = now ^ 0x9E37_79B9;
        let mut frame = 0usize;
        let mut idle_frame = 0usize;
        let mut look_index = 0usize;
        let mut looking = false;
        let mut paused = false;
        let mut idle_pause_until = 0u32;
        let mut next_frame = now.wrapping_add(IDLE_FRAME_MS);
        let mut next_look = now.wrapping_add(random_between(
            &mut rng, LOOK_DELAY_MIN_MS, LOOK_DELAY_MAX_MS
        ));

        api.touch_moves(false);
        draw(api, frame);

        loop {
            now = api.now();

            if !paused && reached(now, next_frame) {
                if looking {
                    look_index += 1;
                    if look_index >= LOOK_FRAMES {
                        // Finish the look, settle back into breathing, then wait
                        // for the next random idle event.
                        looking = false;
                        look_index = 0;
                        idle_frame = 0;
                        frame = 0;
                        idle_pause_until = 0;
                        next_look = now.wrapping_add(random_between(
                            &mut rng, LOOK_DELAY_MIN_MS, LOOK_DELAY_MAX_MS
                        ));
                        next_frame = now.wrapping_add(IDLE_FRAME_MS);
                    } else {
                        frame = IDLE_FRAMES + look_index;
                        next_frame = now.wrapping_add(LOOK_FRAME_MS);
                    }
                } else if reached(now, next_look) {
                    looking = true;
                    look_index = 0;
                    frame = IDLE_FRAMES;
                    next_frame = now.wrapping_add(LOOK_FRAME_MS);
                } else if idle_pause_until != 0 && !reached(now, idle_pause_until) {
                    next_frame = idle_pause_until;
                } else {
                    idle_pause_until = 0;
                    idle_frame = (idle_frame + 1) % IDLE_FRAMES;
                    frame = idle_frame;
                    next_frame = now.wrapping_add(IDLE_FRAME_MS);
                    if idle_frame == IDLE_FRAMES - 1 {
                        idle_pause_until = now.wrapping_add(IDLE_PAUSE_MS);
                        next_frame = idle_pause_until;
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
                },
            }
        }
    }
}
