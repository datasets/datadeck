//! Post panel (right column, `P`). Placeholder until the Post package.

use super::DeckView;
use super::state::ItemId;
use super::style::*;
use gpui::{prelude::*, *};

pub(super) fn render(view: &DeckView, _: &mut Window, cx: &mut Context<DeckView>) -> AnyElement {
    let Some(post) = &view.state.post else {
        return div().into_any_element();
    };
    let name = match &post.item {
        ItemId::Mine(_, slug) => slug.clone(),
        ItemId::Found(id) => format!("found:{id}"),
    };
    div()
        .w(px(420.))
        .flex_none()
        .h_full()
        .border_l_1()
        .border_color(rgb(RULE))
        .child(placeholder(
            "Post",
            format!("{name} · {}", post.channel.label()),
        ))
        .child(
            div()
                .px(px(20.))
                .flex()
                .child(
                    accent_button("deck-post-close", "Close").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.state.post = None;
                            cx.notify();
                        },
                    )),
                ),
        )
        .into_any_element()
}
