use gpui::{Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use gpui_pages::{PageManager, prelude::*};

#[rustfmt::skip]
#[path = "pages_modules.rs"]
pub mod pages;

include_pages!();

fn main() {
    let app = gpui_kit::application().use_pages();

    app.run_with(move |cx: &mut App|{
        gpui_kit::init(cx);

        let bounds = Bounds::centered(None, size(px(1024.0), px(680.0)), cx);
        let show = true;
        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            show,
            focus: show,
            titlebar: Some(TitlebarOptions {
                title: Some("Rift".into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            ..Default::default()
        };
        
        let result = cx.open_window(window_options, |window, cx|{
            PageManager::mount(PAGE_ROUTES, "/", window, cx).expect("failed to moun initial page")
        });

        match result {
            Ok(_) => cx.activate(true),
            Err(err) => {
                eprintln!("{err}");
                cx.quit();
            }
            
        }
    });
}
