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
    const DIM: u16 = 0x526A;
    const PANEL: u16 = 0x18E3;
    const FOOD: u16 = 0xFCA0;
    const JOY: u16 = 0xFFE0;
    const SLEEP: u16 = 0x5DFF;
    const LOVE: u16 = 0xF56E;
    const FRAME_BYTES: usize = 1152;
    const FRAMES: [u8; 20] = [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19];

    #[derive(Clone, Copy)]
    struct Needs { food: u8, joy: u8, sleep: u8, stress: u8 }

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
        let scale = 3i16;
        let x0 = (api.width as i16 - 144) / 2;
        let y0 = (api.height as i16 - 144) / 2 - 1;
        for y in 0..48usize {
            let mut x = 0usize;
            while x < 48 {
                let c = sprite_pixel(frame, y * 48 + x);
                if c == 0 { x += 1; continue; }
                let start = x;
                x += 1;
                while x < 48 && sprite_pixel(frame, y * 48 + x) == c { x += 1; }
                bar(api, x0 + start as i16 * scale, y0 + y as i16 * scale,
                    (x-start) as i16 * scale, scale, PALETTE[c as usize]);
            }
        }
    }

    // Five individually drawn blocks form a curved, segmented gauge around each button.
    fn gauge(api: &Api, points: &[(i16,i16);5], level: u8, color: u16) {
        for i in 0..5 {
            let c = if i < level as usize { color } else { 0x3186 };
            disc(api, points[i].0, points[i].1, 5, c);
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
        pixel(api,cx-8,cy-9,BG); pixel(api,cx+8,cy-9,BG);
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

    fn draw(api: &Api, frame: usize, needs: Needs, reaction: bool) {
        api.rect(0,0,api.width,api.height,BG);
        // Subtle inner ring keeps the circular watch layout visually framed.
        for x in 34..432i16 {
            let dx=x-233;
            for y in [35i16,430i16] {
                let _ = dx;
                pixel(api,x,y,0x2125);
            }
        }
        let food_arc=[(110,62),(78,70),(58,94),(56,124),(67,151)];
        let joy_arc=[(356,62),(388,70),(408,94),(410,124),(399,151)];
        let sleep_arc=[(110,404),(78,396),(58,372),(56,342),(67,315)];
        let stress_arc=[(356,404),(388,396),(408,372),(410,342),(399,315)];
        gauge(api,&food_arc,needs.food,FOOD);
        gauge(api,&joy_arc,needs.joy,JOY);
        gauge(api,&sleep_arc,needs.sleep,SLEEP);
        gauge(api,&stress_arc,needs.stress,LOVE);

        button(api,110,118,FOOD,needs.food>0,0);
        button(api,356,118,JOY,needs.joy>0,1);
        button(api,110,348,SLEEP,needs.sleep>0,2);
        button(api,356,348,LOVE,needs.stress>0,3);

        draw_mokki(api,frame);
        if reaction {
            // Small sparkle marks appear during a successful interaction.
            pixel(api,218,148,JOY); pixel(api,248,157,JOY);
            pixel(api,206,305,LOVE); pixel(api,260,300,LOVE);
        }
        api.show();
    }

    fn animate(api: &'static Api, needs: Needs) -> bool {
        for f in FRAMES {
            draw(api,f as usize,needs,true);
            if let Some(e)=api.event(120) {
                if e.kind==BUTTON { return true; }
                if e.kind==PAUSE { return false; }
            }
        }
        false
    }

    fn hit(x:i16,y:i16,cx:i16,cy:i16)->bool {
        x>=cx-32 && x<=cx+32 && y>=cy-32 && y<=cy+32
    }

    fn main(api: &'static Api)->i32 {
        let mut needs=Needs{food:3,joy:3,sleep:3,stress:3};
        let mut touch:Option<(i16,i16)>=None;
        let mut paused=false;
        api.touch_moves(true);
        draw(api,0,needs,false);
        loop {
            let Some(e)=api.event(u32::MAX) else { continue };
            match e.kind {
                BUTTON=>return 0,
                PAUSE=>{touch=None;paused=true;}
                RESUME=>{touch=None;paused=false;draw(api,0,needs,false);}
                _ if paused=>{},
                TOUCH_DOWN=>touch=Some((e.x,e.y)),
                TOUCH_MOVE=>{},
                TOUCH_UP=>{
                    if let Some((sx,sy))=touch.take() {
                        let dx=(e.x-sx).abs();
                        let dy=e.y-sy;
                        if dy>30 && dy>dx*2 {
                            needs.stress=5;
                            if animate(api,needs){return 0;}
                        } else {
                            let selected=if hit(e.x,e.y,110,118){Some(0)}
                                else if hit(e.x,e.y,356,118){Some(1)}
                                else if hit(e.x,e.y,110,348){Some(2)}
                                else if hit(e.x,e.y,356,348){Some(3)}
                                else {None};
                            if let Some(k)=selected {
                                match k {
                                    0=>needs.food=core::cmp::min(5,needs.food+1),
                                    1=>needs.joy=core::cmp::min(5,needs.joy+1),
                                    2=>needs.sleep=core::cmp::min(5,needs.sleep+1),
                                    _=>needs.stress=core::cmp::min(5,needs.stress+1),
                                }
                                if animate(api,needs){return 0;}
                            }
                        }
                    }
                    draw(api,0,needs,false);
                }
                _=>{}
            }
        }
    }
}
