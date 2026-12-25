//! Read back only the GPUI window's Metal scene, never the user's desktop.
use super::*;
use std::path::PathBuf;

pub fn start(window: &mut Window, cx: &mut Context<Preview>) {
    let mut args = std::env::args_os().skip(1);
    let Some(flag) = args.next() else {
        return;
    };
    let catalog = flag == "--catalog";
    if !catalog && flag != "--capture" {
        return;
    }
    let dir = PathBuf::from(args.next().expect("--capture or --catalog DIRECTORY"));
    std::fs::create_dir_all(&dir).expect("create screenshot directory");
    cx.set_reduce_motion(true);
    cx.on_next_frame(window, move |_, window, cx| {
        capture(dir, catalog, 0, window, cx)
    });
}

fn capture(dir: PathBuf, catalog: bool, index: usize, window: &mut Window, cx: &Context<Preview>) {
    cx.on_next_frame(window, move |this, window, cx| {
        let t = Theme::current(cx);
        let name = if catalog {
            format!("{:02}-{}.png", index, this.item.name())
        } else {
            format!("{}-{:?}.png", t.style.id(), t.mode).to_lowercase()
        };
        let image = window.render_to_image().expect("render GPUI scene");
        image.save(dir.join(&name)).expect("write screenshot");
        println!("{} × {} {name}", image.width(), image.height());
        let next = index + 1;
        if catalog && let Some(item) = Item::ALL.get(next) {
            this.select(*item);
        } else if !catalog && let Some(style) = Style::ALL.get(next / 2) {
            let mode = [Mode::Light, Mode::Dark][next % 2];
            Theme::new(*style, mode).apply(cx);
        } else {
            cx.quit();
            return;
        }
        cx.notify();
        capture(dir, catalog, next, window, cx);
    });
}
