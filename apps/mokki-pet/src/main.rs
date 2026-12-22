#![cfg_attr(any(target_os = "none", wp2_sim), no_main, cfg_attr(target_os = "none", no_std))]
#[cfg(any(target_os = "none", wp2_sim))] mod sprites;
#[cfg(not(any(target_os = "none", wp2_sim)))] fn main() {}
#[cfg(any(target_os = "none", wp2_sim))]
mod device {
    use crate::sprites::{DATA, FRAME_OFFSETS, PALETTE};
    use cmf_wp2_app::{Api, BUTTON, PAUSE, RESUME};
    cmf_wp2_app::entry!(main);
    cmf_wp2_app::app_icon!();
    cmf_wp2_app::app_features!(0, cmf_wp2_app::MODEL_WP3);
    const BLACK: u16 = 0;
    const W: usize = 128;
    const H: usize = 128;
    const IDLE_FRAMES: usize = 8;
    const LOOK_FRAMES: usize = 8;
    const FRAME_COUNT: usize = IDLE_FRAMES + LOOK_FRAMES;
    const IDLE_FRAME_MS: u32 = 850;
    const IDLE_PAUSE_MS: u32 = 2500;
    const LOOK_FRAME_MS: u32 = 900;
    const LOOK_DELAY_MIN_MS: u32 = 3000;
    const LOOK_DELAY_MAX_MS: u32 = 5000;
    fn reached(now: u32, deadline: u32) -> bool { now.wrapping_sub(deadline) < 0x8000_0000 }
    fn next_random(state: &mut u32) -> u32 {
        let mut x = *state;
        if x == 0 { x = 0xA341_316C; }
        x ^= x << 13; x ^= x >> 17; x ^= x << 5; *state = x; x
    }
    fn random_between(state: &mut u32, min: u32, max: u32) -> u32 { min + next_random(state) % (max-min+1) }
    fn draw_mokki(api: &Api, frame: usize) {
        let scale = 3i16;
        let x0 = (api.width as i16 - (W as i16 * scale)) / 2;
        let y0 = (api.height as i16 - (H as i16 * scale)) / 2;
        let mut pos = FRAME_OFFSETS[frame % FRAME_COUNT];
        let end = FRAME_OFFSETS[(frame % FRAME_COUNT) + 1];
        for y in 0..H {
            let mut x = 0usize;
            while x < W && pos + 1 < end {
                let run = DATA[pos] as usize;
                let colour = DATA[pos + 1] as usize;
                pos += 2;
                if colour != 0 && run != 0 {
                    api.rect(x0 + x as i16 * scale, y0 + y as i16 * scale,
                        (run as i16 * scale) as u16, scale as u16, PALETTE[colour]);
                }
                x += run;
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
                            state = 1;
                            frame = IDLE_FRAMES - 1;
                            next_frame = now.wrapping_add(IDLE_PAUSE_MS);
                            next_look = next_frame.wrapping_add(random_between(&mut rng, LOOK_DELAY_MIN_MS, LOOK_DELAY_MAX_MS));
                        }
                    }
                    1 => {
                        if reached(now, next_look) {
                            state = 2; look_index = 0; frame = IDLE_FRAMES;
                            next_frame = now.wrapping_add(LOOK_FRAME_MS);
                        } else {
                            state = 0; frame = 0;
                            next_frame = now.wrapping_add(IDLE_FRAME_MS);
                        }
                    }
                    _ => {
                        if look_index + 1 < LOOK_FRAMES {
                            look_index += 1; frame = IDLE_FRAMES + look_index;
                            next_frame = now.wrapping_add(LOOK_FRAME_MS);
                        } else {
                            state = 0; frame = 0;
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
                    RESUME => { paused = false; next_frame = api.now().wrapping_add(IDLE_FRAME_MS); draw(api, frame); }
                    _ => {}
                }
            }
        }
    }
}
