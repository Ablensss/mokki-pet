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

    const WHITE: u16 = 0xFFFF;
    const DIM: u16 = 0x526A;
    const PANEL: u16 = 0x18E3;
    const FOOD: u16 = 0xFCA0;
    const JOY: u16 = 0xFFE0;
    const SLEEP: u16 = 0x5DFF;
    const LOVE: u16 = 0xF56E;
    const FRAME_WIDTH: usize = 64;
    const FRAME_HEIGHT: usize = 48;
    const FRAME_BYTES: usize = FRAME_WIDTH * FRAME_HEIGHT / 2;
    const FRAME_COUNT: usize = 48;

    #[derive(Clone, Copy)]
    struct Needs { food: u8, joy: u8, sleep: u8, love: u8 }

    fn pixel(api: &Api, x: i16, y: i16, color: u16) {
        if x >= 0 && y >= 0 && x < api.width as i16 && y < api.height as i16 {
            api.rect(x, y, 1, 1, color);
        }
    }

    fn disc(api: &Api, cx: i16, cy: i16, r: i16, color: u16) {
        let rr = r * r;
        for y in -r..=r { for x in -r..=r {
            if x*x + y*y <= rr { pixel(api, cx+x, cy+y, color); }
        }}
    }

    fn bar(api: &Api, x: i16, y: i16, w: i16, h: i16, color: u16) {
        if w > 0 && h > 0 { api.rect(x, y, w as u16, h as u16, color); }
    }

    fn sprite_pixel(frame: usize, p: usize) -> u8 {
        let b = DATA[frame * FRAME_BYTES + p / 2];
        if p & 1 == 0 { b >> 4 } else { b & 15 }
    }

    fn draw_mokki(api: &Api, frame: usize) {
        // Large pet, but leave the corner controls readable and responsive.
        // UI controls are drawn after the sprite so the pet can never cover them.
        let scale = 4i16;
        let width = (FRAME_WIDTH as i16) * scale;
        let height = (FRAME_HEIGHT as i16) * scale;
        let x0 = (api.width as i16 - width) / 2;
        let y0 = (api.height as i16 - height) / 2 - 1;
        let frame = frame % FRAME_COUNT;
        for y in 0..FRAME_HEIGHT {
            let mut x = 0usize;
            while x < FRAME_WIDTH {
                let c = sprite_pixel(frame, y * FRAME_WIDTH + x);
                if c == 0 { x += 1; continue; }
                let run = x;
                x += 1;
                while x < FRAME_WIDTH && sprite_pixel(frame, y * FRAME_WIDTH + x) == c { x += 1; }
                bar(api, x0 + run as i16 * scale, y0 + y as i16 * scale,
                    (x-run) as i16 * scale, scale, PALETTE[c as usize]);
            }
        }
    }

    // Local watch time selects the scene; no phone connection or network is needed.
    fn day_phase(api: &Api) -> u8 {
        match api.time() {
            Some(t) if t.hour >= 5 && t.hour < 8 => 2,   // dawn
            Some(t) if t.hour >= 8 && t.hour < 17 => 0, // day
            Some(t) if t.hour >= 17 && t.hour < 21 => 1,// sunset
            Some(_) => 3,                               // night
            None => 0,                                  // safe fallback until RTC sync
        }
    }

    fn background(api: &Api, phase: u8) {
        let (top, mid, low, grass) = match phase {
            1 => (0xF2A5, 0xC98B, 0x7B6D, 0x4D86),
            2 => (0x9B7D, 0xB29B, 0xD2B0, 0x5D87),
            3 => (0x10A5, 0x212B, 0x3135, 0x1932),
            _ => (0x6D7F, 0x9E9F, 0xC6D9, 0x4E87),
        };
        api.rect(0, 0, 466, 466, top);
        for y in (70..350).step_by(35) {
            let c = if y < 175 { mid } else { low };
            api.rect(0, y, 466, 35, c);
        }
        api.rect(0, 360, 466, 106, grass);
        // Two soft meadow layers create depth without expensive full-screen effects.
        api.rect(0, 374, 466, 14, if phase == 3 { 0x2145 } else { 0x6D8B });
        api.rect(0, 392, 466, 8, if phase == 3 { 0x1932 } else { 0x7EAC });
        if phase == 3 {
            for (x,y) in [(34,42),(88,93),(151,35),(205,78),(282,48),(344,96),(420,39),(390,150),(58,190),(240,132),(318,205)] {
                pixel(api,x,y,0xFFFF);
            }
            disc(api, 374, 68, 23, 0xEFDF);
            disc(api, 385, 58, 21, top);
        } else {
            let sun = if phase == 1 { 0xFDC0 } else { 0xFFE0 };
            disc(api, if phase == 1 { 233 } else { 380 }, if phase == 1 { 115 } else { 72 }, 24, sun);
            disc(api, if phase == 1 { 233 } else { 380 }, if phase == 1 { 115 } else { 72 }, 30, if phase == 1 { 0xD9A4 } else { 0xF5C0 });
        }
        // Tiny flowers on the meadow.
        for (x,y) in [(35,414),(92,438),(154,405),(309,429),(390,410),(438,444),(250,447)] {
            pixel(api,x,y,0xFFFF); pixel(api,x+1,y,0xF56E); pixel(api,x,y+1,0xFFE0);
        }
    }

    fn gauge(api: &Api, points: &[(i16,i16);5], level: u8, color: u16) {
        for i in 0..5 {
            disc(api, points[i].0, points[i].1, 5, if i < level as usize { color } else { 0x3186 });
        }
    }

    fn food_icon(api: &Api, cx: i16, cy: i16, color: u16) {
        bar(api,cx-13,cy-5,20,10,color); bar(api,cx+3,cy-9,7,8,color);
        bar(api,cx+5,cy+3,7,8,color); bar(api,cx+8,cy-12,3,5,WHITE);
        bar(api,cx+8,cy+8,3,5,WHITE);
    }
    fn joy_icon(api: &Api, cx: i16, cy: i16, color: u16) {
        bar(api,cx-17,cy-5,34,13,color); bar(api,cx-10,cy-12,20,9,color);
        disc(api,cx-10,cy+9,4,WHITE); disc(api,cx+11,cy+9,4,WHITE);
        pixel(api,cx-8,cy-9,0x0841); pixel(api,cx+8,cy-9,0x0841);
    }
    fn sleep_icon(api: &Api, cx: i16, cy: i16, color: u16) {
        bar(api,cx-17,cy-2,34,13,color); bar(api,cx-17,cy-11,5,24,color);
        bar(api,cx-11,cy-9,12,7,WHITE); bar(api,cx+2,cy-9,12,7,WHITE);
        bar(api,cx+14,cy+10,4,7,color);
    }
    fn love_icon(api: &Api, cx: i16, cy: i16, color: u16) {
        disc(api,cx-7,cy-5,8,color); disc(api,cx+7,cy-5,8,color);
        for y in 0..13 { let half = 13-y; for x in -half..=half { pixel(api,cx+x,cy+y-1,color); } }
    }

    fn button(api: &Api, cx: i16, cy: i16, color: u16, active: bool, kind: u8) {
        disc(api,cx,cy,34,0x39E7);
        disc(api,cx,cy,31,if active { 0x2945 } else { PANEL });
        let ink = if active { color } else { DIM };
        match kind {
            0 => food_icon(api,cx,cy,ink),
            1 => joy_icon(api,cx,cy,ink),
            2 => sleep_icon(api,cx,cy,ink),
            _ => love_icon(api,cx,cy,ink),
        }
    }

    fn bubble(api: &Api, x: i16, y: i16, text: &str, accent: u16) {
        bar(api,x,y,118,25,0xFFFF);
        bar(api,x+4,y+4,110,17,0xFFFF);
        pixel(api,x+12,y+25,0xFFFF); pixel(api,x+17,y+29,0xFFFF);
        api.text(x+8,y+5,text,accent);
    }

    fn draw(api: &Api, frame: usize, needs: Needs, phase: u8, action: u8) {
        background(api,phase);
        let food_arc=[(110,62),(78,70),(58,94),(56,124),(67,151)];
        let joy_arc=[(356,62),(388,70),(408,94),(410,124),(399,151)];
        let sleep_arc=[(110,404),(78,396),(58,372),(56,342),(67,315)];
        let love_arc=[(356,404),(388,396),(408,372),(410,342),(399,315)];
        // Small floating meadow island under Mokki, safely between the lower buttons.
        disc(api,233,318,69,if phase==3 { 0x2145 } else { 0x3D66 });
        disc(api,233,312,64,if phase==3 { 0x2D67 } else { 0x5E88 });
        for (x,y) in [(190,280),(211,270),(242,273),(270,286),(178,310),(286,315)] {
            pixel(api,x,y,if phase==3 { 0x6D8B } else { 0xB7D7 });
        }
        draw_mokki(api,frame);
        // Draw controls last: they stay fully visible and visually above Mokki.
        gauge(api,&food_arc,needs.food,FOOD);
        gauge(api,&joy_arc,needs.joy,JOY);
        gauge(api,&sleep_arc,needs.sleep,SLEEP);
        gauge(api,&love_arc,needs.love,LOVE);
        button(api,110,118,FOOD,needs.food>0,0);
        button(api,356,118,JOY,needs.joy>0,1);
        button(api,110,348,SLEEP,needs.sleep>0,2);
        button(api,356,348,LOVE,needs.love>0,3);
        // Need-driven expressions. User actions temporarily take priority.
        if action == 0 {
            if needs.food <= 1 { bubble(api,174,151,"KUSHAT?",FOOD); }
            else if needs.sleep <= 1 { bubble(api,174,151,"Zzz...",SLEEP); }
            else if needs.love <= 1 {
                pixel(api,278,218,0x5DFF); pixel(api,279,223,0x5DFF); pixel(api,278,228,0x5DFF);
            } else if needs.joy <= 1 { bubble(api,174,151,"IGRAT?",JOY); }
        } else if action == 1 { bubble(api,174,151,"NYAM-NYAM",FOOD); }
        else if action == 2 { bubble(api,174,151,"IGRA!",JOY); }
        else if action == 3 { bubble(api,174,151,"Zzz...",SLEEP); }
        else if action == 4 { pixel(api,278,218,LOVE); pixel(api,279,223,LOVE); }
        if action != 0 && action < 5 {
            pixel(api,218,148,JOY); pixel(api,248,157,JOY);
            pixel(api,206,305,LOVE); pixel(api,260,300,LOVE);
        }
        api.show();
    }

    fn animate(api: &'static Api, needs: Needs, action: u8) -> bool {
        let phase = day_phase(api);
        // Six optimized 8-frame sequences: idle, butterfly, petting, emotions, reactions, needs.
        let (start, count) = match action {
            0 => (0, 8),
            1 => (40, 8), // food
            2 => (40, 8), // play
            3 => (40, 8), // sleep
            4 => (16, 8), // petting
            5 => (8, 8),  // butterfly
            6 => (24, 8), // emotions
            7 => (32, 8), // mixed reactions
            _ => (0, 8),
        };
        for i in 0..count {
            draw(api, start + i, needs, phase, action);
            if let Some(e) = api.event(130) {
                if e.kind == BUTTON { return true; }
                if e.kind == PAUSE { return false; }
            }
        }
        false
    }

    fn hit(x:i16,y:i16,cx:i16,cy:i16)->bool {
        x>=cx-36 && x<=cx+36 && y>=cy-36 && y<=cy+36
    }

    fn main(api: &'static Api)->i32 {
        let mut needs=Needs{food:3,joy:3,sleep:3,love:3};
        let mut touch:Option<(i16,i16)>=None;
        let mut paused=false;
        let mut last_decay=api.now();
        let mut next_idle=api.now().wrapping_add(7000);
        let mut idle_frame=0usize;
        api.touch_moves(true);
        draw(api,0,needs,day_phase(api),0);
        loop {
            let now=api.now();
            if now.wrapping_sub(last_decay) >= 900_000 {
                last_decay=now;
                match (now / 900_000) % 4 {
                    0=>needs.food=needs.food.saturating_sub(1),
                    1=>needs.joy=needs.joy.saturating_sub(1),
                    2=>needs.sleep=needs.sleep.saturating_sub(1),
                    _=>needs.love=needs.love.saturating_sub(1),
                }
                draw(api,idle_frame,needs,day_phase(api),0);
            }
            if now.wrapping_sub(next_idle) < 0x8000_0000 {
                // Short, gentle idle sequence; random-looking interval of 7–11 seconds.
                let idle_action = match idle_frame % 8 { 2 => 5, 5 => 6, 7 => 7, _ => 0 };
                let _=animate(api,needs,idle_action);
                idle_frame=(idle_frame+1)%8;
                next_idle=api.now().wrapping_add(7000 + ((api.now()/37)%4000));
                draw(api,idle_frame,needs,day_phase(api),0);
            }
            match api.event(100) {
                None => {},
                Some(e) => match e.kind {
                    BUTTON=>return 0,
                    PAUSE=>{touch=None;paused=true;}
                    RESUME=>{touch=None;paused=false;draw(api,idle_frame,needs,day_phase(api),0);}
                    _ if paused=>{},
                    TOUCH_DOWN=>touch=Some((e.x,e.y)),
                    TOUCH_MOVE=>{},
                    TOUCH_UP=>{
                        if let Some((sx,sy))=touch.take() {
                            let dx=(e.x-sx).abs();
                            let dy=e.y-sy;
                            if dy>30 && dy>dx*2 {
                                needs.love=5;
                                if animate(api,needs,4){return 0;}
                            } else {
                                let selected=if hit(e.x,e.y,110,118){Some(0)}
                                    else if hit(e.x,e.y,356,118){Some(1)}
                                    else if hit(e.x,e.y,110,348){Some(2)}
                                    else if hit(e.x,e.y,356,348){Some(3)}
                                    else {None};
                                if let Some(k)=selected {
                                    match k {
                                        0=>{needs.food=core::cmp::min(5,needs.food+1); if animate(api,needs,1){return 0;}},
                                        1=>{needs.joy=core::cmp::min(5,needs.joy+1); if animate(api,needs,2){return 0;}},
                                        2=>{needs.sleep=core::cmp::min(5,needs.sleep+1); if animate(api,needs,3){return 0;}},
                                        _=>{needs.love=core::cmp::min(5,needs.love+1); if animate(api,needs,4){return 0;}},
                                    }
                                }
                            }
                        }
                        draw(api,idle_frame,needs,day_phase(api),0);
                    }
                    _=>{}
                }
            }
        }
    }
}
