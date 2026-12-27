use dioxus::prelude::*;

use crate::{components::{CardText, rem}, game::{Card, ColorSkin, GameState, GameVariant, RANK_FONT_STR, RANK_MAX, RankSkin, ScreenState, Skin, Suit}};

#[component]
fn Emph(children: Element) -> Element {
    rsx! {
        strong {
            color: "#ff0",
            {children}
        }
    }
}

fn rank_text(text: &str) -> Element {
    rsx! {
        span {
            font_family: RANK_FONT_STR,
            font_size: "1.2em",
            {text}
        }
    }
}

#[component]
fn MaxRank(skin: Skin) -> Element {
    match skin.ranks {
        RankSkin::Numbers => rank_text(&RANK_MAX.to_string()),
        RankSkin::Traditional => rsx! {
            "King"
        }
    }
    
}

#[component]
pub fn Help(mut game_state: Signal<GameState>) -> Element {
    let st = game_state.read();
    let skin = st.skin;

    let stack_example = || {
        let mut ite = [
            Card { rank: 5, suit: Suit::Spades, tapped: false },
            Card { rank: 4, suit: Suit::Hearts, tapped: false },
            Card { rank: 3, suit: Suit::Clubs, tapped: false },
            Card { rank: 2, suit: Suit::Hearts, tapped: false },
        ].into_iter().map(|card| {
            rsx! {
                CardText { 
                    card, skin, color_mode: crate::game::ColorMode::Light,
                }
            }
        });


        let last = ite.next().unwrap();
        rsx! {
            {ite.next().unwrap()},
            for x in ite { "–", {x} },
            " can be placed on ", {last}
        }
    };

    let num_cards_desc = match st.variant {
        GameVariant::Easy => "a card",
        GameVariant::Medium => "two cards",
        GameVariant::Hard => "three cards",
        GameVariant::GoldRush => "cards",
    };

    rsx! {
        div {
            style: "display: flex; flex-direction: column; align-items: center; font-size: 3.9rem; color: #fff; padding: 4rem;",
            class: "help",

            div {
                text_align: "left",

                p {
                    margin_top: "0",
                    "The ",Emph {"tableau"}," consists of 7 columns. Face-up cards in the tableau are stacked by " Emph{"decrementing ranks"} " and 
                    " Emph{"alternating color"} " (",
                    {if skin.colors != ColorSkin::FourColor {"red/black"} else {"warm/cool"}}
                    ,"). Such stacks of any size can be moved as a unit. (e.g. ",{stack_example()}")"
                }

                p {
                    Emph {"NOTE:"}, " To move cards, click to select a card or stack, then click the destination. ", Emph{"“Drag and drop” is not required."}
                }

                p {
                    "Face-down cards in the tableau are revealed when exposed. An empty tableau column can only be filled by a card stack headed by a "
                    MaxRank { skin } "."
                }

                p {
                    "Click on the ",Emph{"stock"}," to deal {num_cards_desc} to the ",Emph{"waste"},". Only the frontmost card of the waste can be moved."
                }

                p {
                    "When the stock runs out, you may click its space to recycle the waste pile back into a new stock."
                }

                if st.variant == GameVariant::GoldRush {
                    p {
                        "In the Gold Rush variant, you are only allowed three passes through the stock. The first pass deals cards three at a time, decreasing \
                        by one card on each subsequent pass."
                    }
                }

                p {
                    "To ",Emph{"win the game"},", stack all the cards to the " Emph{"foundations"} " in incrementing order by suit."
                }

                p {
                    Emph{"Shortcut note:"}," Double-clicking on a card will try to move it to the foundations if possible."
                }

                div {
                    position: "absolute",
                    bottom: rem(2.),
                    width: "92rem",
                    display: "flex",
                    justify_content: "center",

                    // a {
                    //     href: VIDEO_GAMEPLAY,
                    //     target: "_blank",
                    //     text_decoration: "none",
                    //     margin_right: rem(4.),
                    //     div {
                    //         width: rem(30.),
                    //         position: "relative",
                    //         class: "game-button",
                    //         "Example video"
                    //     }
                    // }

                    div {
                        width: rem(30.),
                        position: "relative",
                        class: "game-button",
                        onclick: move |_| game_state.write().screen_state = ScreenState::Game,
                        "Back to game"
                    }
                }
            }
        }
    }
}