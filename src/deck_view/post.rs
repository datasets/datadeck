//! Post panel (`P`): the chart, each channel's caption from `PROMOTION.md` (or one
//! drafted from the title or note), its length, where each channel stands, and the
//! actions Copy text, Copy image, Open story and Open in X. Nothing is posted from
//! the app and nothing is written to Factory. The List puts the panel in the Found
//! column's place; the Wall puts it in a 420 px column at the side.
//!
//! Each tab marks a posted (✓) or approved (•) channel, and a line under the count
//! says where the selected channel stands; Triage, which has the room, lists every
//! channel instead. The caption box, meta line and channel list are shared with it.

use super::state::{ChannelState, Draft, DraftChannel, ItemId, Primary};
use super::style::*;
use super::thumbs::{POST_THUMB, fit_inside, png_size};
use super::{DeckView, ViewMode};
use crate::factory::{Channel, MineKind, link_ranges};
use gpui::{prelude::*, *};
use std::sync::Arc;

const IMAGE_H: f32 = 224.;

pub(super) fn render(view: &DeckView, _: &mut Window, cx: &mut Context<DeckView>) -> AnyElement {
    let Some(post) = view.state.post.clone() else {
        return div().into_any_element();
    };
    let id = post.item.clone();
    let Some(draft) = view.draft(&id) else {
        return div().into_any_element();
    };
    let Some(copy) = draft.channel(post.channel).cloned() else {
        return div().into_any_element();
    };
    let send = view
        .state
        .send
        .clone()
        .filter(|s| s.item == id && copy.id == Channel::Bluesky);
    let body = match &send {
        Some(send) => div().child(super::send::render(view, send, cx)),
        None => div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(caption_box(&copy.text))
            .child(meta_line(view, &id, &draft, &copy))
            .child(state_line(&copy.state))
            .children(account_hint(view, &id, copy.id, cx))
            .children(promotion_hint(view, &id, copy.id))
            .children(super::tool::render(view, &id, copy.id, cx)),
    };
    div()
        .size_full()
        .min_w_0()
        .flex()
        .flex_col()
        .child(header(view, &id, cx))
        .child(
            div()
                .id("deck-post-body")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .px(px(20.))
                .pt(px(14.))
                .pb(px(8.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .children(chart(view, &id))
                .child(tabs(&draft, copy.id, cx))
                .child(body),
        )
        .child(footer(view, &id, &copy, send.is_none(), cx))
        .into_any_element()
}

/// "Post  arctic-sea-ice" with the Esc hint, which also closes the panel.
fn header(view: &DeckView, id: &ItemId, cx: &mut Context<DeckView>) -> Div {
    let name = match id {
        ItemId::Mine(_, slug) => slug.clone(),
        ItemId::Found(found) => view
            .found_item(*found)
            .map(|f| f.host.clone())
            .unwrap_or_default(),
    };
    div()
        .flex_none()
        .h(px(40.))
        .flex()
        .items_end()
        .gap(px(10.))
        .px(px(20.))
        .pb(px(4.))
        .child(
            div()
                .flex_none()
                .font_family(SANS)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(15.))
                .line_height(px(20.))
                .child("Post"),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .font_family(MONO)
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(rgb(DIM))
                .child(name),
        )
        // The List always shows the selection, so only the Wall offers Esc here.
        .when(view.state.mode != ViewMode::List, |s| {
            s.child(
                div()
                    .id("deck-post-close")
                    .flex_none()
                    .cursor_pointer()
                    .child(key_hint("esc"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.post = None;
                        this.state.detail = false;
                        cx.notify();
                    })),
            )
        })
}

/// The chart (or a capture's preview) whole, on white inside a 1 px rule.
fn chart(view: &DeckView, id: &ItemId) -> Option<Div> {
    let image = post_image(view, id)?;
    // 380 px column, less the frame's padding and rule.
    let bounds = (366., IMAGE_H);
    let (w, h) = png_size(image.bytes())
        .map(|size| fit_inside(size, bounds))
        .unwrap_or(bounds);
    Some(
        div()
            .flex_none()
            .border_1()
            .border_color(rgb(RULE))
            .bg(rgb(PAPER))
            .p(px(6.))
            .flex()
            .justify_center()
            .child(
                div()
                    .w(px(w))
                    .h(px(h))
                    .child(img(image).size_full().object_fit(ObjectFit::Contain)),
            ),
    )
}

fn post_image(view: &DeckView, id: &ItemId) -> Option<Arc<Image>> {
    match id {
        ItemId::Mine(..) => {
            let path = view.mine_item(id)?.chart.as_ref()?;
            view.thumbnail(path, POST_THUMB)
        }
        ItemId::Found(found) => view.found_item(*found)?.thumbnail.clone(),
    }
}

/// One tab per channel in the copy, X first. The tab only picks which text shows.
fn tabs(draft: &Draft, active: Channel, cx: &mut Context<DeckView>) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_wrap()
        .border_b_1()
        .border_color(rgb(RULE))
        .font_family(SANS)
        .text_size(px(13.))
        .children(draft.channels.iter().map(|c| {
            let on = c.id == active;
            let channel = c.id;
            let mark = match c.state {
                ChannelState::Posted(_) => Some(("✓", INK)),
                ChannelState::Approved => Some(("•", ACC)),
                ChannelState::DraftReady | ChannelState::Drafted => None,
            };
            div()
                .id(("deck-post-tab", channel as usize))
                .relative()
                .px(px(9.))
                .pt(px(6.))
                .pb(px(7.))
                .line_height(px(17.))
                .cursor_pointer()
                .whitespace_nowrap()
                .text_color(rgb(if on { INK } else { MID }))
                .when(on, |s| {
                    s.font_weight(FontWeight::MEDIUM).child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .h(px(2.))
                            .bg(rgb(ACC)),
                    )
                })
                .hover(|s| s.text_color(rgb(INK)))
                .flex()
                .items_center()
                .gap(px(4.))
                .child(channel.label())
                .children(mark.map(|(mark, colour)| {
                    div()
                        .font_family(MONO)
                        .font_weight(FontWeight::NORMAL)
                        .text_size(px(11.))
                        .text_color(rgb(colour))
                        .child(mark)
                }))
                .on_click(cx.listener(move |this, _, _, cx| this.set_post_channel(channel, cx)))
        }))
}

/// The caption as it will be posted (read-only), links in the accent, in a 1 px
/// ink box.
pub(super) fn caption_box(text: &str) -> Div {
    let style = HighlightStyle {
        color: Some(rgb(ACC).into()),
        ..Default::default()
    };
    let links = link_ranges(text).into_iter().map(|r| (r, style));
    div()
        .flex_none()
        .border_1()
        .border_color(rgb(INK))
        .rounded(px(RADIUS))
        .px(px(12.))
        .py(px(10.))
        .font_family(SANS)
        .text_size(px(14.))
        .line_height(px(20.))
        .text_color(rgb(INK))
        .child(StyledText::new(text.to_owned()).with_highlights(links))
}

/// "X · 267 / 280   alt text ✓   from PROMOTION.md", with a brief "Copied" in place
/// of the source after a copy.
pub(super) fn meta_line(view: &DeckView, id: &ItemId, draft: &Draft, copy: &DraftChannel) -> Div {
    let (count, over) = super::state::count_label(copy.id, &copy.text);
    let right = match view.flash_for(id) {
        Some(flash) => div().text_color(rgb(ACC)).child(flash.to_owned()),
        None => div().child(draft.source.label()),
    };
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(12.))
        .whitespace_nowrap()
        .font_family(MONO)
        .text_size(px(11.5))
        .line_height(px(16.))
        .text_color(rgb(MID))
        .child(div().when(over, |s| s.text_color(rgb(ACC))).child(count))
        .when(draft.has_alt, |s| s.child("alt text ✓"))
        .child(div().flex_1())
        .child(right)
}

/// Where the selected channel stands: "draft ready", "approved", "posted x.com/…".
fn state_line(state: &ChannelState) -> Div {
    let posted = matches!(state, ChannelState::Posted(_));
    // A plain line: a one-line clamp here measured the text too short.
    div()
        .flex_none()
        .w_full()
        .overflow_hidden()
        .whitespace_nowrap()
        .font_family(MONO)
        .text_size(px(11.5))
        .line_height(px(16.))
        .text_color(rgb(if posted { INK } else { MID }))
        .child(state.label())
}

/// Each channel and where it stands in `PROMOTION.md`: posted, approved or draft
/// ready. Display only, so there are no checkboxes. With `active`, a row picks the
/// channel tab.
pub(super) fn channel_list(
    draft: &Draft,
    active: Option<Channel>,
    cx: &mut Context<DeckView>,
) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .border_t_1()
        .border_color(rgb(RULE))
        .children(draft.channels.iter().map(|c| {
            let channel = c.id;
            let on = active == Some(channel);
            let posted = matches!(c.state, ChannelState::Posted(_));
            div()
                .id(("deck-post-channel", channel as usize))
                .h(px(30.))
                .flex()
                .items_center()
                .gap(px(10.))
                .border_b_1()
                .border_color(rgb(RULE))
                .font_family(SANS)
                .text_size(px(13.))
                .when(on, |s| s.font_weight(FontWeight::MEDIUM))
                .when(active.is_some(), |s| {
                    s.cursor_pointer().on_click(
                        cx.listener(move |this, _, _, cx| this.set_post_channel(channel, cx)),
                    )
                })
                .child(div().flex_none().child(channel.label()))
                .child(div().flex_1())
                .child(
                    div()
                        .flex_none()
                        .whitespace_nowrap()
                        .font_family(MONO)
                        .font_weight(FontWeight::NORMAL)
                        .text_size(px(11.5))
                        .text_color(rgb(if posted { INK } else { MID }))
                        .child(c.state.label()),
                )
        }))
}

/// A text action drawn as an underlined link (`.lnk`).
pub(super) fn link_action(id: &'static str, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .cursor_pointer()
        .font_family(SANS)
        .text_size(px(13.))
        .line_height(px(17.))
        .text_color(rgb(MID))
        .border_b_1()
        .border_color(rgb(DIM))
        .hover(|s| s.text_color(rgb(INK)))
        .child(label)
}

/// The label of the Open story action: "Open story", "Open dataset" or "Open page".
pub(super) fn open_label(id: &ItemId) -> &'static str {
    match id {
        ItemId::Mine(MineKind::Story, _) => "Open story",
        ItemId::Mine(..) => "Open dataset",
        ItemId::Found(_) => "Open page",
    }
}

/// A story whose `PROMOTION.md` could not be read, or has no channel sections, shows
/// drafted copy; this says why the Deck will not post it itself.
fn promotion_hint(view: &DeckView, id: &ItemId, channel: Channel) -> Option<Div> {
    let item = view.mine_item(id)?;
    let unusable = item.promotion_file
        && item
            .promotion
            .as_ref()
            .is_none_or(|p| p.channels.is_empty());
    (channel == Channel::Bluesky && unusable).then(|| {
        div()
            .font_family(SANS)
            .text_size(px(12.5))
            .line_height(px(17.))
            .text_color(rgb(MID))
            .child(
                "This story has a PROMOTION.md that could not be read or has no channel sections, so the Deck does not post it. Fix the file; the owner's post tool posts it.",
            )
    })
}

/// "Add Bluesky account": drafted copy can be posted from the app once there is one.
fn account_hint(
    view: &DeckView,
    id: &ItemId,
    channel: Channel,
    cx: &mut Context<DeckView>,
) -> Option<Div> {
    (channel == Channel::Bluesky && view.wants_bluesky_account(id)).then(|| {
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .font_family(SANS)
            .text_size(px(12.5))
            .text_color(rgb(MID))
            .child(
                link_action("deck-post-add-account", "Add Bluesky account")
                    .on_click(cx.listener(|this, _, _, cx| this.open_accounts(cx))),
            )
            .child("to post from here.")
    })
}

fn footer(
    view: &DeckView,
    id: &ItemId,
    copy: &DraftChannel,
    with_primary: bool,
    cx: &mut Context<DeckView>,
) -> Div {
    let channel = copy.id;
    let primary = view.primary_for(id, channel, &copy.text);
    let has_image = post_image(view, id).is_some();
    let (copy_id, image_id, story_id, primary_id) =
        (id.clone(), id.clone(), id.clone(), id.clone());
    div()
        .flex_none()
        .px(px(20.))
        .pt(px(8.))
        .pb(px(14.))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(12.))
        .when(primary != Primary::CopyText, |s| {
            s.child(
                link_action("deck-post-copy", "Copy text").on_click(
                    cx.listener(move |this, _, _, cx| this.copy_text(&copy_id, channel, cx)),
                ),
            )
        })
        .when(has_image, |s| {
            s.child(
                link_action("deck-post-image", "Copy image")
                    .on_click(cx.listener(move |this, _, _, cx| this.copy_image(&image_id, cx))),
            )
        })
        .child(
            link_action("deck-post-open", open_label(id))
                .on_click(cx.listener(move |this, _, _, cx| this.open_story(&story_id, cx))),
        )
        .when(view.tool_applies(id, channel), |s| {
            let check_id = id.clone();
            s.child(
                link_action("deck-post-check-tool", "Check with post tool").on_click(
                    cx.listener(move |this, _, _, cx| this.check_with_tool(&check_id, channel, cx)),
                ),
            )
        })
        .child(div().flex_1())
        .when(with_primary, |s| {
            s.child(
                accent_button("deck-post-primary", primary.label())
                    .child(
                        div()
                            .font_family(MONO)
                            .text_size(px(11.))
                            .opacity(0.8)
                            .child("⌘↵"),
                    )
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.primary(&primary_id, channel, cx)),
                    ),
            )
        })
}
