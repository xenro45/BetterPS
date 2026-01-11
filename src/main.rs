use gpui::*;
use gpui_component::{button::*, *};
use gpui_component_assets::Assets;

pub struct HelloWorld;

impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        
        div()
            .size_full()
            .flex()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                // Sidebar
                div()
                    .w_16()
                    .h_full()
                    .border_r_1()
                    .border_color(theme.border)
                    .bg(theme.muted)
                    .flex()
                    .flex_col()
                    .items_center()
                    .py_4()
                    .gap_6()
                    .child(Icon::new(IconName::Inbox).size(px(20.)))
                    .child(Icon::new(IconName::Bot).size(px(20.))),
            )
            .child(
                // Main Content
                div()
                    .flex_1()
                    .v_flex()
                    .gap_4()
                    .items_center()
                    .justify_center()
                    .child("Hello, World!")
                    .child(
                        Button::new("action")
                            .primary()
                            .icon(IconName::Inbox)
                            .label("Launch")
                            .on_click(|_, _, _| println!("Launched!")),
                    ),
            )
    }
}

fn main() {
    let app = Application::new().with_assets(Assets);

    app.run(move |cx| {
        // This must be called before using any GPUI Component features.
        gpui_component::init(cx);

        cx.spawn(async move |cx| {
            cx.open_window(WindowOptions::default(), |window, cx| {
                let view = cx.new(|_| HelloWorld);
                // This first level on the window, should be a Root.
                cx.new(|cx| Root::new(view, window, cx))
            })?;

            Ok::<_, anyhow::Error>(())
        })
        .detach();
    });
}