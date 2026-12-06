use dioxus::prelude::*;
use shiftpay_ipc::{AppBootstrapDto, ThemeDto};

use crate::components::doodle::{ButtonVariant, DoodleBadge, DoodleButton};
use crate::components::icons::{DoodleIcon, Icon};

#[component]
pub fn SettingsScreen(
    data: AppBootstrapDto,
    on_theme_change: EventHandler<ThemeDto>,
    on_select_profile: EventHandler<String>,
    on_open_new_profile: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "sp-stack sp-fade-up",
            h2 { style: "margin: 0; font-size: 20px; font-weight: 900;", "Settings & Profiles" }

            // Theme Card
            div { class: "doodle-card sp-stack",
                div { style: "font-weight: 900; font-size: 16px;", "Doodle Theme" }
                div { class: "sp-chips",
                    for (t, ic, label) in [
                        (ThemeDto::Light, DoodleIcon::Sun, "Light Sketchbook"),
                        (ThemeDto::Dark, DoodleIcon::Moon, "Dark Chalkboard"),
                        (ThemeDto::System, DoodleIcon::Smartphone, "System"),
                    ] {
                        button {
                            r#type: "button",
                            class: if data.theme == t { "sp-chip sp-chip--active" } else { "sp-chip" },
                            onclick: move |_| on_theme_change.call(t),
                            Icon { name: ic, size: 15 }
                            span { "{label}" }
                        }
                    }
                }
            }

            // Work Profiles Card
            div { class: "doodle-card sp-stack",
                div { class: "sp-row sp-row--between",
                    div { style: "font-weight: 900; font-size: 16px;", "Work Profiles" }
                    DoodleButton {
                        label: "Add Profile".to_string(),
                        variant: ButtonVariant::Mint,
                        small: true,
                        icon: Some(DoodleIcon::Plus),
                        onclick: move |_| on_open_new_profile.call(()),
                    }
                }

                for p in data.profiles.iter() {
                    {
                        let pid = p.id.clone();
                        let is_active = data.active_profile_id.as_deref() == Some(&p.id);
                        rsx! {
                            div {
                                class: "doodle-card doodle-card--alt doodle-card--clickable",
                                style: "padding: 12px;",
                                onclick: move |_| on_select_profile.call(pid.clone()),
                                div { class: "sp-row sp-row--between",
                                    div {
                                        div { style: "font-weight: 900; font-size: 15px;", "{p.name}" }
                                        div { style: "font-size: 12px; font-weight: 700; color: var(--ink-muted);",
                                            "{p.formatted_hourly_rate}/hr • OT {p.overtime_multiplier}x after {p.regular_daily_hours}h"
                                        }
                                    }
                                    if is_active {
                                        DoodleBadge { label: "Active".to_string(), tone: "mint".to_string() }
                                    } else {
                                        DoodleBadge { label: "Switch".to_string(), tone: "ghost".to_string() }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
