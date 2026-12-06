use dioxus::prelude::*;

use crate::components::doodle::{ButtonVariant, DoodleButton};
use crate::components::icons::DoodleIcon;
use crate::components::mascot::{MascotIllustration, TickyPose};

#[component]
pub fn SplashScreen(on_continue: EventHandler<()>) -> Element {
    rsx! {
        div { class: "sp-app sp-app--full",
            div { class: "sp-splash sp-fade-up",
                MascotIllustration { pose: TickyPose::Splash, size: 176 }
                div { class: "sp-wordmark", "ShiftPay" }
                div { class: "sp-progress-track", aria_label: "Loading ShiftPay",
                    div { class: "sp-progress-fill" }
                }
                div { style: "margin-top: 8px;",
                    DoodleButton {
                        label: "Skip Intro".to_string(),
                        variant: ButtonVariant::Ghost,
                        small: true,
                        trailing_icon: Some(DoodleIcon::ArrowRight),
                        onclick: move |_| on_continue.call(()),
                    }
                }
            }
        }
    }
}
