use dioxus::prelude::*;

use crate::{components::rem, game::{GameVariant, GameState, ScreenState}};

#[component]
fn Choice(
    name: String,
    description: String,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        div {
            style: "text-align: center; border: 0.5rem solid #00B163; border-radius: 2rem; padding: 2rem; margin-top: 7rem;",
            onclick,
            {name},
            br {},
            div {
                font_size: rem(3.5),
                {description},
            }
        }
    }
}

#[component]
pub fn NewGame(game_state: Signal<GameState>) -> Element {
    rsx! {
        div {
            font_size: rem(6.),
            text_align: "center",
            color: "#fff",
            margin: rem(4.),

            p {
                margin_top: rem(10.),

                "Welcome to Klondike Solitaire!"
                br {}
                "Please choose a variant:",
            }

            Choice {
                name: "Easy",
                description: "One card is dealt at a time from the stock.",
                onclick: move |_| game_state.write().new_game_with_variant(GameVariant::Easy),
            }

            Choice {
                name: "Medium",
                description: "Two cards are dealt at a time from the stock.",
                onclick: move |_| game_state.write().new_game_with_variant(GameVariant::Medium),
            }

            Choice {
                name: "Hard",
                description: "Three cards are dealt at a time from the stock.",
                onclick: move |_| game_state.write().new_game_with_variant(GameVariant::Hard),
            }

            Choice {
                name: "Gold Rush",
                description: "A unique variant — 3 passes only, starting at 3 stock cards dealt, then decreasing by 1 per pass.",
                onclick: move |_| game_state.write().new_game_with_variant(GameVariant::GoldRush),
            }

            if !game_state.read().new_player {
                button {
                    margin_top: rem(10.),
                    onclick: move |_| game_state.write().screen_state = ScreenState::Game,
                    "Cancel",
                }
            }
            
        }
        
    }
}