#![cfg_attr(any(target_os = "none", wp2_sim), no_main, cfg_attr(target_os = "none", no_std))]

#[cfg(any(target_os = "none", wp2_sim))]
mod sprites;
#[cfg(any(target_os = "none", wp2_sim))]
mod background_data;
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
    const FRAME_COUNT: usize = 16;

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

    fn b64_value(c: u8) -> u8 {
        match c { b'A'..=b'Z'=>c-b'A', b'a'..=b'z'=>c-b'a'+26,
            b'0'..=b'9'=>c-b'0'+52, b'+'=>62, b'/'=>63, _=>0 }
    }
    fn b64_byte(s: &str, index: usize) -> u8 {
        let bytes=s.as_bytes();
        let base=(index/3)*4;
        let a=b64_value(bytes[base]);
        let b=b64_value(bytes[base+1]);
        let c=if bytes[base+2]==b'=' {0} else {b64_value(bytes[base+2])};
        let d=if bytes[base+3]==b'=' {0} else {b64_value(bytes[base+3])};
        match index%3 { 0=>(a<<2)|(b>>4), 1=>(b<<4)|(c>>2), _=>(c<<6)|d }
    }
    fn background(api: &Api, _phase: u8) {
        // 58x58, 8-colour RGB565 sunset scene, scaled 8x to 464x464.
        let data=crate::background_data::BG_RLE_B64;
        let mut palette=[0u16;8];
        for i in 0..8 {
            palette[i]=((b64_byte(data,i*2) as u16)<<8)|b64_byte(data,i*2+1) as u16;
        }
        let mut byte=16usize;
        let mut pos=0usize;
        while pos<58*58 {
            let count=b64_byte(data,byte) as usize;
            let color=b64_byte(data,byte+1) as usize;
            byte+=2;
            let mut left=count;
            while left>0 {
                let x=pos%58;
                let y=pos/58;
                let n=core::cmp::min(left,58-x);
                api.rect((x*8) as i16,(y*8) as i16,(n*8) as u16,8,palette[color]);
                pos+=n;
                left-=n;
            }
        }
        api.rect(464,0,2,466,palette[0]);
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

    fn hit(x:i16,y:i16,cx:i16,cy:i16)->bool {
        x>=cx-36 && x<=cx+36 && y>=cy-36 && y<=cy+36
    }

    fn main(api: &'static Api)->i32 {
        let mut needs=Needs{food:3,joy:3,sleep:3,love:3};
        let mut touch:Option<(i16,i16)>=None;
        let mut paused=false;
        let mut last_decay=api.now();
        let mut next_frame=api.now().wrapping_add(220);
        let mut animation_frame=0usize;
        let mut looking=false;
        let mut next_look=api.now().wrapping_add(5_000);
        api.touch_moves(true);
        draw(api,animation_frame,needs,day_phase(api),0);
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
                draw(api,animation_frame,needs,day_phase(api),0);
            }
            // Non-blocking seated idle animation. Keep polling touch events separately.
            if now.wrapping_sub(next_frame) < 0x8000_0000 {
                if looking {
                    if animation_frame < 15 {
                        animation_frame += 1;
                    } else {
                        looking = false;
                        animation_frame = 0;
                        next_look = now.wrapping_add(5_000);
                    }
                } else if now.wrapping_sub(next_look) < 0x8000_0000 {
                    looking = true;
                    animation_frame = 8;
                } else {
                    animation_frame = (animation_frame + 1) % 8;
                }
                next_frame=now.wrapping_add(240);
                draw(api,animation_frame,needs,day_phase(api),0);
            }
            match api.event(100) {
                None => {},
                Some(e) => match e.kind {
                    BUTTON=>return 0,
                    PAUSE=>{touch=None;paused=true;}
                    RESUME=>{touch=None;paused=false;draw(api,animation_frame,needs,day_phase(api),0);}
                    _ if paused=>{},
                    TOUCH_DOWN=>touch=Some((e.x,e.y)),
                    TOUCH_MOVE=>{},
                    TOUCH_UP=>{
                        if let Some((sx,sy))=touch.take() {
                            let dx=(e.x-sx).abs();
                            let dy=e.y-sy;
                            if dy>30 && dy>dx*2 {
                                needs.love=core::cmp::min(5,needs.love.saturating_add(1));
                            } else {
                                let selected=if hit(e.x,e.y,110,118){Some(0)}
                                    else if hit(e.x,e.y,356,118){Some(1)}
                                    else if hit(e.x,e.y,110,348){Some(2)}
                                    else if hit(e.x,e.y,356,348){Some(3)}
                                    else {None};
                                if let Some(k)=selected {
                                    match k {
                                        0=>needs.food=core::cmp::min(5,needs.food.saturating_add(1)),
                                        1=>needs.joy=core::cmp::min(5,needs.joy.saturating_add(1)),
                                        2=>needs.sleep=core::cmp::min(5,needs.sleep.saturating_add(1)),
                                        _=>needs.love=core::cmp::min(5,needs.love.saturating_add(1)),
                                    }
                                }
                            }
                        }
                        draw(api,animation_frame,needs,day_phase(api),0);
                    }
                    _=>{}
                }
            }
        }
    }
}
