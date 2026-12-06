use dioxus::prelude::*;
use shiftpay_ipc::{CreateProfileInput, CurrencyPresetDto};

use crate::components::icons::{DoodleIcon, Icon};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainTab {
    Home,
    Shifts,
    PayCheck,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Mint,
    Amber,
    Coral,
    Sky,
    Ghost,
}

impl ButtonVariant {
    fn class(self) -> &'static str {
        match self {
            ButtonVariant::Primary => "doodle-btn",
            ButtonVariant::Mint => "doodle-btn doodle-btn--mint",
            ButtonVariant::Amber => "doodle-btn doodle-btn--amber",
            ButtonVariant::Coral => "doodle-btn doodle-btn--coral",
            ButtonVariant::Sky => "doodle-btn doodle-btn--sky",
            ButtonVariant::Ghost => "doodle-btn doodle-btn--ghost",
        }
    }
}

#[component]
pub fn DoodleButton(
    label: String,
    #[props(default = ButtonVariant::Primary)] variant: ButtonVariant,
    #[props(default = false)] full_width: bool,
    #[props(default = false)] small: bool,
    #[props(default = None)] icon: Option<DoodleIcon>,
    #[props(default = None)] trailing_icon: Option<DoodleIcon>,
    #[props(default = None)] aria_label: Option<String>,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    let mut cls = variant.class().to_string();
    if full_width {
        cls.push_str(" doodle-btn--full");
    }
    if small {
        cls.push_str(" doodle-btn--sm");
    }
    if label.is_empty() {
        cls.push_str(" doodle-btn--icon");
    }
    let icon_size = if small { 16 } else { 18 };

    rsx! {
        button {
            r#type: "button",
            class: "{cls}",
            aria_label: aria_label.unwrap_or_default(),
            onclick: move |e| onclick.call(e),
            if let Some(ic) = icon {
                Icon { name: ic, size: icon_size }
            }
            if !label.is_empty() {
                span { "{label}" }
            }
            if let Some(tc) = trailing_icon {
                Icon { name: tc, size: icon_size }
            }
        }
    }
}

#[component]
pub fn DoodleBadge(
    label: String,
    #[props(default = "sun".to_string())] tone: String,
) -> Element {
    let cls = match tone.as_str() {
        "mint" => "doodle-badge doodle-badge--mint",
        "amber" => "doodle-badge doodle-badge--amber",
        "coral" => "doodle-badge doodle-badge--coral",
        "sky" => "doodle-badge doodle-badge--sky",
        "ghost" => "doodle-badge doodle-badge--ghost",
        _ => "doodle-badge",
    };

    rsx! {
        span { class: "{cls}", "{label}" }
    }
}

#[component]
pub fn DoodleStatTile(
    label: String,
    value: String,
    #[props(default = false)] alt: bool,
) -> Element {
    let cls = if alt {
        "doodle-card doodle-card--alt"
    } else {
        "doodle-card"
    };

    rsx! {
        div { class: "{cls}",
            div { class: "sp-stat-label", "{label}" }
            div { class: "sp-stat-value tabular", "{value}" }
        }
    }
}

#[component]
pub fn DoodleBottomNav(active_tab: MainTab, on_select: EventHandler<MainTab>) -> Element {
    let items = [
        (MainTab::Home, DoodleIcon::Clock, "Home"),
        (MainTab::Shifts, DoodleIcon::Ledger, "Shifts"),
        (MainTab::PayCheck, DoodleIcon::Calculator, "Pay Check"),
        (MainTab::Settings, DoodleIcon::Settings, "Settings"),
    ];

    rsx! {
        nav { class: "sp-bottom-nav", aria_label: "Main navigation",
            for (tab, icon, label) in items {
                button {
                    r#type: "button",
                    class: if active_tab == tab { "sp-nav-item sp-nav-item--active" } else { "sp-nav-item" },
                    onclick: move |_| on_select.call(tab),
                    Icon { name: icon, size: 20 }
                    span { "{label}" }
                }
            }
        }
    }
}

#[component]
pub fn ProfileFormFields(
    presets: Vec<CurrencyPresetDto>,
    submit_label: String,
    #[props(default = None)] submit_trailing_icon: Option<DoodleIcon>,
    on_submit: EventHandler<CreateProfileInput>,
) -> Element {
    let first_preset = presets.first().cloned().unwrap_or(CurrencyPresetDto {
        code: "USD".into(),
        symbol: "$".into(),
        minor_units: 2,
    });

    let mut name = use_signal(String::new);
    let mut role_title = use_signal(String::new);
    let mut currency_code = use_signal(move || first_preset.code.clone());
    let mut currency_symbol = use_signal(move || first_preset.symbol.clone());
    let mut currency_minor_units = use_signal(move || first_preset.minor_units);
    let mut is_custom_currency = use_signal(|| false);
    let mut hourly_rate = use_signal(String::new);
    let mut regular_daily_hours = use_signal(|| "8".to_string());
    let mut overtime_multiplier = use_signal(|| "1.5".to_string());
    let mut default_break = use_signal(|| "30".to_string());
    let mut local_error = use_signal(|| Option::<String>::None);

    let handle_submit = move |_| {
        if name().trim().is_empty() {
            local_error.set(Some("Please enter a job or profile name.".into()));
            return;
        }
        if hourly_rate().trim().is_empty() {
            local_error.set(Some("Please enter your hourly rate.".into()));
            return;
        }
        let break_mins = default_break().trim().parse::<u32>().unwrap_or(0);
        local_error.set(None);
        on_submit.call(CreateProfileInput {
            name: name(),
            role_title: role_title(),
            currency_code: currency_code(),
            currency_symbol: currency_symbol(),
            currency_minor_units: currency_minor_units(),
            hourly_rate: hourly_rate(),
            regular_daily_hours: regular_daily_hours(),
            overtime_multiplier: overtime_multiplier(),
            default_unpaid_break_mins: break_mins,
            accent_tag: "sun".into(),
        });
    };

    rsx! {
        div { class: "sp-stack",
            if let Some(err) = local_error() {
                div { class: "sp-error-banner",
                    span { "{err}" }
                }
            }

            div { class: "doodle-field",
                label { class: "doodle-label", "Job / Profile Name *" }
                input {
                    class: "doodle-input",
                    placeholder: "e.g. Morning Cafe, Night Warehouse",
                    value: "{name}",
                    oninput: move |e| name.set(e.value()),
                }
            }

            div { class: "doodle-field",
                label { class: "doodle-label", "Role (Optional)" }
                input {
                    class: "doodle-input",
                    placeholder: "e.g. Barista, Crew Lead",
                    value: "{role_title}",
                    oninput: move |e| role_title.set(e.value()),
                }
            }

            div { class: "doodle-field",
                label { class: "doodle-label", "Currency *" }
                div { class: "sp-chips",
                    for preset in presets.iter() {
                        {
                            let p = preset.clone();
                            let active = !is_custom_currency() && currency_code() == p.code;
                            rsx! {
                                button {
                                    r#type: "button",
                                    class: if active { "sp-chip sp-chip--active" } else { "sp-chip" },
                                    onclick: move |_| {
                                        is_custom_currency.set(false);
                                        currency_code.set(p.code.clone());
                                        currency_symbol.set(p.symbol.clone());
                                        currency_minor_units.set(p.minor_units);
                                    },
                                    "{p.code} ({p.symbol})"
                                }
                            }
                        }
                    }
                    button {
                        r#type: "button",
                        class: if is_custom_currency() { "sp-chip sp-chip--active" } else { "sp-chip" },
                        onclick: move |_| is_custom_currency.set(true),
                        "Custom"
                    }
                }
            }

            if is_custom_currency() {
                div { class: "sp-grid-2",
                    div { class: "doodle-field",
                        label { class: "doodle-label", "Code" }
                        input {
                            class: "doodle-input",
                            placeholder: "KRW",
                            value: "{currency_code}",
                            oninput: move |e| currency_code.set(e.value()),
                        }
                    }
                    div { class: "doodle-field",
                        label { class: "doodle-label", "Symbol" }
                        input {
                            class: "doodle-input",
                            placeholder: "₩",
                            value: "{currency_symbol}",
                            oninput: move |e| currency_symbol.set(e.value()),
                        }
                    }
                }
            }

            div { class: "sp-grid-2",
                div { class: "doodle-field",
                    label { class: "doodle-label", "Hourly Rate ({currency_symbol}) *" }
                    input {
                        class: "doodle-input tabular",
                        r#type: "number",
                        step: "any",
                        placeholder: "0.00",
                        value: "{hourly_rate}",
                        oninput: move |e| hourly_rate.set(e.value()),
                    }
                }
                div { class: "doodle-field",
                    label { class: "doodle-label", "Regular Hours / Day" }
                    input {
                        class: "doodle-input tabular",
                        r#type: "number",
                        step: "0.5",
                        value: "{regular_daily_hours}",
                        oninput: move |e| regular_daily_hours.set(e.value()),
                    }
                }
            }

            div { class: "sp-grid-2",
                div { class: "doodle-field",
                    label { class: "doodle-label", "Overtime Multiplier" }
                    input {
                        class: "doodle-input tabular",
                        r#type: "number",
                        step: "0.05",
                        value: "{overtime_multiplier}",
                        oninput: move |e| overtime_multiplier.set(e.value()),
                    }
                }
                div { class: "doodle-field",
                    label { class: "doodle-label", "Default Break (mins)" }
                    input {
                        class: "doodle-input tabular",
                        r#type: "number",
                        value: "{default_break}",
                        oninput: move |e| default_break.set(e.value()),
                    }
                }
            }

            DoodleButton {
                label: submit_label,
                variant: ButtonVariant::Mint,
                full_width: true,
                trailing_icon: submit_trailing_icon,
                onclick: handle_submit,
            }
        }
    }
}
