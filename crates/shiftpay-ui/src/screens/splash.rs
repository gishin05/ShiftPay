use dioxus::prelude::*;

use crate::components::mascot::{MascotIllustration, TickyPose};

#[component]
pub fn SplashScreen() -> Element {
    rsx! {
        div { class: "sp-app sp-app--full",
            div { class: "sp-splash sp-fade-up",
                MascotIllustration { pose: TickyPose::Splash, size: 176 }
                div { class: "sp-wordmark", "ShiftPay" }
                div { class: "sp-progress-track", aria_label: "Loading ShiftPay",
                    div { class: "sp-progress-fill" }
                }
            }
        }
    }
}
