use gpui_pages::prelude::*;

#[rustfmt::skip]
#[path = "pages_modules.rs"]
pub mod pages;

include_pages!();

fn main() {
    gpui_platform::application()
        .use_pages()
        .routes(PAGE_ROUTES)
        .title("Rift")
        .run();
}
