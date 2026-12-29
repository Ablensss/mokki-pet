#![cfg_attr(any(target_os = "none", wp2_sim), no_main, cfg_attr(target_os = "none", no_std))]

#[cfg(not(any(target_os = "none", wp2_sim)))]
fn main() {}

#[cfg(any(target_os = "none", wp2_sim))]
mod device {
    use cmf_wp2_app::{Api, BUTTON, CROWN, PAUSE, RESUME};

    cmf_wp2_app::entry!(main);
    cmf_wp2_app::app_icon!();
    cmf_wp2_app::app_features!(0, cmf_wp2_app::MODEL_WP3);

    const BLACK: u16 = 0x0000;
    const WHITE: u16 = 0xFFFF;
    const ORANGE: u16 = 0xFD20;
    const RED: u16 = 0xF800;
    const YELLOW: u16 = 0xFFE0;
    const BROWN: u16 = 0x8A20;
    const DARK_BROWN: u16 = 0x5120;
    const BLUE: u16 = 0x05BF;
    const LIGHT_BLUE: u16 = 0x7DFF;
    const GREY: u16 = 0x8410;

    struct Quote { a: &'static str, b: &'static str, c: &'static str }

    static QUOTES: [Quote; 18] = [
        Quote { a: "Если цель не движется,", b: "передвинь её сам.", c: "" },
        Quote { a: "Не тормози. Тормоза", b: "придумали не победители.", c: "" },
        Quote { a: "Даже кирпич знает:", b: "главное — держать удар.", c: "" },
        Quote { a: "Когда жизнь закрывает дверь,", b: "Стэтхэм открывает стену.", c: "" },
        Quote { a: "У судьбы две руки.", b: "Обе лучше не злить.", c: "" },
        Quote { a: "Если вокруг одни акулы,", b: "стань причиной паники.", c: "" },
        Quote { a: "План был идеальный.", b: "Но появился понедельник.", c: "" },
        Quote { a: "Сила не в кулаках.", b: "Сила в расписании зала.", c: "" },
        Quote { a: "Не ищи лёгкий путь.", b: "Он всё равно без парковки.", c: "" },
        Quote { a: "Кто рано встаёт,", b: "тот первым видит дедлайн.", c: "" },
        Quote { a: "Молчание — золото.", b: "Особенно на допросе.", c: "" },
        Quote { a: "Волки не спрашивают дорогу.", b: "Они проверяют навигатор.", c: "" },
        Quote { a: "Не бойся глубины.", b: "Бойся мокрых носков.", c: "" },
        Quote { a: "Успех любит тишину.", b: "Но взрыв звучит убедительней.", c: "" },
        Quote { a: "Если тебя списали,", b: "вернись с процентами.", c: "" },
        Quote { a: "Жизнь — как бокс.", b: "Иногда ты просто груша.", c: "" },
        Quote { a: "Не каждый герой в плаще.", b: "Некоторые в спортивках.", c: "" },
        Quote { a: "Сначала думай.", b: "Потом эффектно уходи.", c: "" },
    ];

    fn rect(api: &Api, x: i16, y: i16, w: i16, h: i16, color: u16) {
        if w > 0 && h > 0 { api.rect(x, y, w as u16, h as u16, color); }
    }

    fn disc(api: &Api, cx: i16, cy: i16, r: i16, color: u16) {
        let rr = r * r;
        for dy in -r..=r {
            let mut dx = -r;
            while dx <= r {
                if dx * dx + dy * dy <= rr {
                    let start = dx;
                    while dx <= r && dx * dx + dy * dy <= rr { dx += 1; }
                    rect(api, cx + start, cy + dy, dx - start, 1, color);
                } else { dx += 1; }
            }
        }
    }

    fn centered(api: &Api, y: i16, s: &str, color: u16) {
        let n = s.chars().count() as i16;
        api.text(233 - n * 8, y, s, color);
    }

    fn wrap_index(i: isize) -> usize {
        i.rem_euclid(QUOTES.len() as isize) as usize
    }

    fn draw_bear(api: &Api, x: i16, step: usize) {
        let y = 326;
        disc(api, x, y, 34, DARK_BROWN);
        disc(api, x + 31, y - 24, 25, BROWN);
        disc(api, x + 14, y - 47, 10, BROWN);
        disc(api, x + 48, y - 46, 10, BROWN);
        disc(api, x + 43, y - 20, 4, BLACK);
        disc(api, x + 56, y - 12, 7, BROWN);
        disc(api, x + 60, y - 12, 3, BLACK);
        let swing = if step % 2 == 0 { 0 } else { 8 };
        rect(api, x - 21, y + 18, 12, 30 - swing, DARK_BROWN);
        rect(api, x + 4, y + 18, 12, 30 - (8 - swing), DARK_BROWN);
        rect(api, x + 25, y + 5, 8, 18, BROWN);
    }

    fn draw_shark(api: &Api, x: i16, step: usize) {
        let y = 326;
        // Body: scan-line ellipse, tail and dorsal fin.
        for row in 0..35i16 {
            let half = if row < 17 { row * 2 + 3 } else { (34 - row) * 2 + 3 };
            rect(api, x - half, y - 17 + row, half * 2, 1, BLUE);
        }
        rect(api, x - 47, y - 4, 22, 8, BLUE);
        for row in 0..18i16 {
            let half = if row < 9 { row * 2 } else { (17 - row) * 2 };
            rect(api, x - 48 + half, y - 21 + row, 2, 1, LIGHT_BLUE);
        }
        for row in 0..17i16 {
            let half = if row < 8 { row * 2 } else { (16 - row) * 2 };
            rect(api, x - 5 + half, y - 17 + row, 2, 1, LIGHT_BLUE);
        }
        disc(api, x + 29, y - 5, 3, WHITE);
        disc(api, x + 30, y - 5, 1, BLACK);
        rect(api, x + 34, y + 7, 10, 2, WHITE);
        if step % 2 == 0 { rect(api, x - 3, y + 18, 15, 3, LIGHT_BLUE); }
    }

    fn effect(api: &Api, kind: usize, frame: usize) {
        let f = frame as i16;
        match kind % 3 {
            0 => {
                let r = 8 + f * 7;
                disc(api, 233, 324, r, if frame % 2 == 0 { ORANGE } else { YELLOW });
                disc(api, 233, 324, r / 2, RED);
                // Eight chunky rays, deliberately cheap to render.
                let len = 12 + f * 3;
                rect(api, 233 - 2, 324 - r - len, 4, len, YELLOW);
                rect(api, 233 - 2, 324 + r, 4, len, ORANGE);
                rect(api, 233 - r - len, 322, len, 4, ORANGE);
                rect(api, 233 + r, 322, len, 4, YELLOW);
                rect(api, 233 - r - len, 324 - r - len, len, 4, RED);
                rect(api, 233 + r, 324 + r, len, 4, RED);
            }
            1 => draw_bear(api, -55 + f * 58, frame),
            _ => draw_shark(api, -65 + f * 61, frame),
        }
    }

    fn draw(api: &Api, index: usize, kind: usize, frame: usize) {
        rect(api, 0, 0, 466, 466, BLACK);
        // Dramatic top bar.
        rect(api, 28, 42, 410, 3, ORANGE);
        centered(api, 62, "STATHAM 42", WHITE);
        centered(api, 91, "МУДРОСТЬ ДНЯ", ORANGE);
        centered(api, 126, "ПРОКРУТИ КОЛЁСИКО", GREY);

        effect(api, kind, frame);

        let q = &QUOTES[index];
        // Opaque quote panel keeps the words readable over the action.
        rect(api, 34, 176, 398, 112, 0x18E3);
        rect(api, 34, 176, 398, 3, ORANGE);
        centered(api, 198, q.a, WHITE);
        centered(api, 228, q.b, WHITE);
        if !q.c.is_empty() { centered(api, 258, q.c, WHITE); }

        centered(api, 370, "АКУЛА • МЕДВЕДЬ • ВЗРЫВ", ORANGE);
        centered(api, 402, "МЕМЫ, НЕ ЦИТАТЫ АКТЁРА", GREY);
        centered(api, 438, "КОЛЁСИКО = СЛЕДУЮЩАЯ", WHITE);
        api.show();
    }

    fn animate(api: &'static Api, index: &mut usize, kind: usize) -> bool {
        for frame in 0..10usize {
            draw(api, *index, kind, frame);
            match api.event(55) {
                Some(e) if e.kind == BUTTON => return true,
                Some(e) if e.kind == CROWN => *index = wrap_index(*index as isize + e.delta as isize),
                Some(e) if e.kind == PAUSE => loop {
                    match api.event(u32::MAX) {
                        Some(r) if r.kind == RESUME => break,
                        Some(r) if r.kind == BUTTON => return true,
                        _ => {}
                    }
                },
                _ => {}
            }
        }
        false
    }

    fn main(api: &'static Api) -> i32 {
        let mut index = (api.now() as usize) % QUOTES.len();
        draw(api, index, index % 3, 0);
        loop {
            match api.event(u32::MAX) {
                Some(e) if e.kind == BUTTON => return 0,
                Some(e) if e.kind == CROWN => {
                    index = wrap_index(index as isize + e.delta as isize);
                    let kind = index % 3;
                    if animate(api, &mut index, kind) { return 0; }
                    draw(api, index, index % 3, 9);
                }
                Some(e) if e.kind == PAUSE => loop {
                    match api.event(u32::MAX) {
                        Some(r) if r.kind == RESUME => { draw(api, index, index % 3, 0); break; }
                        Some(r) if r.kind == BUTTON => return 0,
                        _ => {}
                    }
                },
                _ => {}
            }
        }
    }
}
