use gpui_pages::prelude::*;

pub struct HomePage;

impl Page for HomePage {
    fn new(_: &mut Context<Self>) -> Self {
        Self
    }

    fn options() -> PageOptions {
        PageOptions::default().title("Rift")
    }

    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child("Rift")
    }
}
