use dioxus::prelude::*;
use glam::Vec2;

use crate::{components::{CARD_BORDER_RADIUS_RATIO, CARD_HEIGHT_RATIO, CardComponent, CardFrame, Movement, SkinTrait, rem}, game::{AnimationAct, AnimationKey, Board, BoardPos, Card, DepotRole, NUM_DEPOTS, RANK_MAX, Skin, Suit}};

#[component]
pub fn BoardComponent(
    position: Vec2,
    board: Board,
    skin: Skin,

    show_refresh: bool,

    #[props(default)]
    onclick: EventHandler<BoardPos>,
    #[props(default)]
    ondoubleclick: EventHandler<BoardPos>,
    #[props(default)]
    animation_key: AnimationKey,
    #[props(default)]
    is_won: bool,
) -> Element {
    let card_width = 11f32;
    let card_height = card_width * CARD_HEIGHT_RATIO;
    let spacer_x = 1f32;
    let spacer_y = 1.5f32;

    let pos_x = |i: usize| {
        2. + (card_width + spacer_x) * i as f32 + if i == DepotRole::Tableau.number_of() {spacer_x} else {0.}
    };

    let start_y = 2f32;
    let pos_y = |i: usize| start_y + (card_height + spacer_y) * i as f32;
    let column_card_offset = Vec2::new(0., 6.);

    let get_pos = |depot: usize, ord: usize| {
        let (role, index) = DepotRole::role_and_subindex(depot).unwrap();
        match role {
            DepotRole::Foundation => 
                Vec2::new(pos_x(index), pos_y(0)),
            DepotRole::Stock => 
                Vec2::new(pos_x(DepotRole::Tableau.number_of()-1), pos_y(0)),
            DepotRole::Waste => 
                Vec2::new(pos_x(DepotRole::Tableau.number_of()), pos_y(0)) + column_card_offset * ord as f32,
            DepotRole::Tableau => 
                Vec2::new(pos_x(index), pos_y(1)) + column_card_offset * ord as f32,
        }
    };

    let get_hint = |depot: usize| {
        let role = DepotRole::role(depot).unwrap();
        match role {
            DepotRole::Foundation => 
                Some(skin.render_rank(&Card { rank: 1, suit: Suit::Spades, tapped: false })),
            DepotRole::Stock => if show_refresh {
                Some(
                    rsx!{
                        span {
                            font_family: "'Noto Emoji'",
                            "♻"
                        }
                    }
                )
            } else {None},
            DepotRole::Waste => 
                None,
            DepotRole::Tableau => 
                Some(skin.render_rank(&Card { rank: RANK_MAX, suit: Suit::Spades, tapped: false }))
        }
    };

    let is_face_up = |depot: usize| {
        DepotRole::role(depot).unwrap().is_face_up()
    };

    let selected_height = if let Some(BoardPos { depot_index, card_index }) = board.selected {
        let d = if DepotRole::role(depot_index).unwrap() == DepotRole::Tableau {
            board.depots[depot_index].len() - card_index - 1
        } else {
            0
        };

        card_height + column_card_offset.y * d as f32
    } else {0.};

    let moving_card = |p1: Vec2, p2: Vec2, card: Card| rsx! {
        Movement {
            src_translate_vec: p1 - p2,
            CardComponent {
                position: p2,
                width: card_width,
                card: card,
                skin,
            }
        }
    };

    let anims = board.animation_acts.iter().enumerate().map(|(i, act)| {
        match act {
            AnimationAct::Move { cards, pos1, pos2, rev } => {
                let mut pos1 = *pos1;
                let mut pos2 = *pos2;
                let rev = *rev;

                if rev { pos1.card_index += cards.len(); }
                let nodes = cards.iter().map(move |card| {
                    if rev { pos1.card_index -= 1; }
                    let p1 = get_pos(pos1.depot_index, pos1.card_index);
                    let p2 = get_pos(pos2.depot_index, pos2.card_index);
                    let res = moving_card(p1, p2, *card);
                    if !rev { pos1.card_index += 1; }
                    pos2.card_index += 1;
                    res
                });

                rsx! {
                    Fragment {
                        key: "{animation_key},{i}", // needed to force remounts, so animations don't get "stale" and refuse to replay
                        {nodes}
                    }
                }
            },
        }
    });

    let waste_background_x = pos_x(DepotRole::Tableau.number_of()) - spacer_x - 0.4;

    let num_passes_pos = Vec2::new(pos_x(DepotRole::Foundation.number_of()) + 3., pos_y(0));
    let num_passes_width = get_pos(DepotRole::Stock.id(0), 0).x - num_passes_pos.x - spacer_x;

    rsx! {
        div {
            position: "absolute",
            top: rem(position.y),
            left: rem(position.x),

            // Indicator for number of passes
            div {
                position: "absolute",
                top: rem(num_passes_pos.y),
                left: rem(num_passes_pos.x),
                font_size: rem(3.75),
                color: "#fff",
                width: rem(num_passes_width),
                text_align: "right",
                "# passes:"
                br {}
                "{board.num_passes}"
            }

            // Waste Divider
            div {
                position: "absolute",
                top: rem(2.),
                left: rem(waste_background_x),
                width: rem(0.5),
                border_radius: rem(0.25),
                height: rem(160.),
                background_color: "#aaa",
            }

            for depot in 0..NUM_DEPOTS {
                if let Some(hint) = get_hint(depot) {
                    CardFrame { 
                        position: get_pos(depot, 0),
                        width: card_width,
                        hint,
                        onclick: move |_| {
                            onclick.call(BoardPos::new(depot, !0))
                        },
                    }
                }

                for i in 0..board.depots[depot].len() {
                    if board.selected == Some(BoardPos::new(depot, i)) {
                        div {
                            position: "absolute",
                            top: rem(get_pos(depot, i).y),
                            left: rem(get_pos(depot, i).x),
                            width: rem(card_width),
                            height: rem(selected_height),
                            background_color: "#ff0",
                            border_radius: rem(card_width * CARD_BORDER_RADIUS_RATIO),
                            class: "selected-halo",
                        }
                    }

                    CardComponent { 
                        position: get_pos(depot, i),
                        width: card_width,
                        card: if is_face_up(depot) {Some(board.depots[depot][i]).take_if(|x| !x.tapped)} else {None},
                        number_hint: if !is_face_up(depot) {i + 1},
                        skin,
                        onclick: move |_| {
                            onclick.call(BoardPos::new(depot, i))
                        },
                        ondoubleclick: move |_| {
                            ondoubleclick.call(BoardPos::new(depot, i))
                        },
                    }
                }
            }

            {anims}

            if is_won {
                div {
                    position: "absolute",
                    top: rem(25.),
                    left: rem(17.5),
                    width: rem(59.),
                    background_color: "#505",
                    padding: rem(3.),
                    color: "#fff",
                    font_size: rem(7.),
                    border_radius: rem(2.),
                    text_align: "center",
                    "YOU WIN!",
                }
            }
        }
    }
}