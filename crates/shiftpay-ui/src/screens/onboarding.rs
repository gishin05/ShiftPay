use dioxus::prelude::*;
use shiftpay_ipc::{CreateProfileInput, CurrencyPresetDto, ThemeDto};

use crate::components::doodle::{ButtonVariant, DoodleBadge, DoodleButton, ProfileFormFields};
use crate::components::icons::{DoodleIcon, Icon};
use crate::components::mascot::{MascotIllustration, TickyPose};

#[component]
pub fn OnboardingScreen(
    presets: Vec<CurrencyPresetDto>,
    current_theme: ThemeDto,
    on_theme_change: EventHandler<ThemeDto>,
    on_complete: EventHandler<(CreateProfileInput, ThemeDto)>,
) -> Element {
    let mut step = use_signal(|| 0usize);

    let (pose, badge, title, body) = match step() {
        0 => (
            TickyPose::Track,
            "Step 1 of 3",
            "Punch In With One Tap",
            "Start your shift, log your breaks, and track overnight hours with ease — your timer keeps working even if you close the app.",
        ),
        1 => (
            TickyPose::Calc,
            "Step 2 of 3",
            "Know Your Exact Pay",
            "See your regular pay and overtime add up automatically. If you get a raise later, your past shifts keep their original pay.",
        ),
        _ => (
            TickyPose::Vault,
            "Step 3 of 3",
            "Set Up Your First Job",
            "Your data stays private on your phone — no sign-up or internet needed. Pick a look and add your job details below.",
        ),
    };

    rsx! {
        div { class: "sp-app sp-app--full sp-stack sp-fade-up",
            div { class: "sp-row sp-row--between",
                div { class: "sp-brand",
                    Icon { name: DoodleIcon::BrandWatch, size: 22 }
                    span { "ShiftPay" }
                }
                DoodleBadge { label: badge.to_string(), tone: "sun".to_string() }
            }

            div { class: "doodle-card doodle-card--alt sp-stack", style: "align-items: center; text-align: center;",
                MascotIllustration { pose, size: 148 }
                h2 { style: "margin: 0; font-size: 22px; font-weight: 900;", "{title}" }
                p { style: "margin: 0; font-size: 14px; font-weight: 600; color: var(--ink-muted);",
                    "{body}"
                }
            }

            div { class: "sp-dots",
                for i in 0..3 {
                    div { class: if step() == i { "sp-dot sp-dot--active" } else { "sp-dot" } }
                }
            }

            if step() < 2 {
                div { class: "sp-grid-2",
                    if step() > 0 {
                        DoodleButton {
                            label: "Back".to_string(),
                            variant: ButtonVariant::Ghost,
                            full_width: true,
                            icon: Some(DoodleIcon::ArrowLeft),
                            onclick: move |_| step.set(step().saturating_sub(1)),
                        }
                    } else {
                        div {}
                    }
                    DoodleButton {
                        label: "Next".to_string(),
                        variant: ButtonVariant::Primary,
                        full_width: true,
                        trailing_icon: Some(DoodleIcon::ArrowRight),
                        onclick: move |_| step.set((step() + 1).min(2)),
                    }
                }
            } else {
                div { class: "doodle-card sp-stack",
                    div { class: "doodle-field",
                        label { class: "doodle-label", "Theme Style" }
                        div { class: "sp-chips",
                            for (t, ic, label) in [
                                (ThemeDto::Light, DoodleIcon::Sun, "Light Sketchbook"),
                                (ThemeDto::Dark, DoodleIcon::Moon, "Dark Chalkboard"),
                                (ThemeDto::System, DoodleIcon::Smartphone, "System"),
                            ] {
                                button {
                                    r#type: "button",
                                    class: if current_theme == t { "sp-chip sp-chip--active" } else { "sp-chip" },
                                    onclick: move |_| on_theme_change.call(t),
                                    Icon { name: ic, size: 15 }
                                    span { "{label}" }
                                }
                            }
                        }
                    }

                    ProfileFormFields {
                        presets,
                        submit_label: "Start Tracking Shifts".to_string(),
                        submit_trailing_icon: Some(DoodleIcon::ArrowRight),
                        on_submit: move |profile| on_complete.call((profile, current_theme)),
                    }
                }

                DoodleButton {
                    label: "Back to Tour".to_string(),
                    variant: ButtonVariant::Ghost,
                    full_width: true,
                    icon: Some(DoodleIcon::ArrowLeft),
                    onclick: move |_| step.set(1),
                }
            }
        }
    }
}
