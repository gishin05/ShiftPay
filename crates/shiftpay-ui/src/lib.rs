mod bridge;
mod components;
mod screens;

use dioxus::prelude::*;
use shiftpay_ipc::{AppBootstrapDto, IpcRequest, IpcResponse, ThemeDto};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use crate::bridge::{apply_theme_to_dom, dispatch_ipc, local_tz_offset_mins};
use crate::components::doodle::{
    ButtonVariant, DoodleBadge, DoodleBottomNav, DoodleButton, MainTab, ProfileFormFields,
};
use crate::components::icons::{DoodleIcon, Icon};
use crate::screens::dashboard::DashboardScreen;
use crate::screens::onboarding::OnboardingScreen;
use crate::screens::pay_estimator::PayEstimatorScreen;
use crate::screens::settings::SettingsScreen;
use crate::screens::shifts::ShiftsScreen;
use crate::screens::splash::SplashScreen;

#[wasm_bindgen(start)]
pub fn start() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut show_splash = use_signal(|| true);
    let mut active_tab = use_signal(|| MainTab::Home);
    let mut error_banner = use_signal(|| Option::<String>::None);
    let mut show_profile_sheet = use_signal(|| false);
    let mut show_new_profile_form = use_signal(|| false);

    let mut bootstrap = use_signal(|| {
        let resp = dispatch_ipc(&IpcRequest::GetBootstrap {
            tz_offset_mins: local_tz_offset_mins(),
        });
        match resp {
            IpcResponse::Bootstrap(dto) => {
                apply_theme_to_dom(dto.theme);
                dto
            }
            IpcResponse::Error { message } => {
                error_banner.set(Some(message));
                AppBootstrapDto {
                    theme: ThemeDto::Light,
                    onboarding_completed: false,
                    active_profile_id: None,
                    profiles: vec![],
                    currency_presets: vec![],
                    active_shift: None,
                    recent_shifts: vec![],
                    paycheck: shiftpay_ipc::PaycheckSummaryDto {
                        profile_name: "—".into(),
                        period_label: "No completed shifts yet".into(),
                        filter_preset: shiftpay_ipc::PaycheckFilterPresetDto::AllUnpaid,
                        date_from: None,
                        date_to: None,
                        shift_count: 0,
                        worked_seconds: 0,
                        regular_seconds: 0,
                        overtime_seconds: 0,
                        formatted_regular_pay: "—".into(),
                        formatted_overtime_pay: "—".into(),
                        formatted_total_pay: "—".into(),
                        shift_ids: vec![],
                        shifts: vec![],
                    },
                    paid_paychecks: vec![],
                    metrics: shiftpay_ipc::DashboardMetricsDto {
                        formatted_today_pay: "—".into(),
                        formatted_total_pay: "—".into(),
                        total_worked_seconds: 0,
                        total_overtime_seconds: 0,
                        completed_shift_count: 0,
                        audit_log_count: 0,
                    },
                    default_clock_in_local: "2026-12-06T09:00".into(),
                    default_clock_out_local: "2026-12-06T17:00".into(),
                    schema_version: 3,
                }
            }
            _ => unreachable!(),
        }
    });

    let mut send_request = move |req: IpcRequest| match dispatch_ipc(&req) {
        IpcResponse::Bootstrap(dto) => {
            apply_theme_to_dom(dto.theme);
            error_banner.set(None);
            bootstrap.set(dto);
        }
        IpcResponse::Error { message } => {
            error_banner.set(Some(message));
        }
        _ => {}
    };

    // Splash loading screen auto-advances after ~950ms.
    use_effect(move || {
        if let Some(window) = web_sys::window() {
            let cb = Closure::once(move || {
                show_splash.set(false);
            });
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                950,
            );
            cb.forget();
        }
    });

    // Authoritative 1-second refresh while a shift is active (never increments local timer).
    use_effect(move || {
        if let Some(window) = web_sys::window() {
            let cb = Closure::wrap(Box::new(move || {
                let has_active = bootstrap.read().active_shift.is_some();
                if has_active {
                    if let IpcResponse::Bootstrap(dto) = dispatch_ipc(&IpcRequest::GetBootstrap {
                        tz_offset_mins: local_tz_offset_mins(),
                    }) {
                        bootstrap.set(dto);
                    }
                }
            }) as Box<dyn FnMut()>);
            let _ = window.set_interval_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                1000,
            );
            cb.forget();
        }
    });

    // Immediate UI refresh when Android Notification Control Panel mutates shift state or app resumes.
    use_effect(move || {
        if let Some(window) = web_sys::window() {
            let sync_cb = Closure::wrap(Box::new(move || {
                if let IpcResponse::Bootstrap(dto) = dispatch_ipc(&IpcRequest::GetBootstrap {
                    tz_offset_mins: local_tz_offset_mins(),
                }) {
                    apply_theme_to_dom(dto.theme);
                    bootstrap.set(dto);
                }
            }) as Box<dyn FnMut()>);

            let fn_ref = sync_cb.as_ref().unchecked_ref();
            let _ = window.add_event_listener_with_callback("shiftpay-native-sync", fn_ref);
            let _ = window.add_event_listener_with_callback("focus", fn_ref);
            if let Some(doc) = window.document() {
                let _ = doc.add_event_listener_with_callback("visibilitychange", fn_ref);
            }
            sync_cb.forget();
        }
    });

    if show_splash() {
        return rsx! {
            SplashScreen {}
        };
    }

    let data = bootstrap();

    if !data.onboarding_completed {
        return rsx! {
            if let Some(err) = error_banner() {
                div { style: "max-width: 540px; margin: 12px auto 0; padding: 0 16px;",
                    div { class: "sp-error-banner",
                        span { "{err}" }
                        button {
                            r#type: "button",
                            aria_label: "Dismiss error",
                            style: "background: none; border: none; color: #fff; cursor: pointer; display: inline-flex; padding: 2px;",
                            onclick: move |_| error_banner.set(None),
                            Icon { name: DoodleIcon::Close, size: 16 }
                        }
                    }
                }
            }
            OnboardingScreen {
                presets: data.currency_presets.clone(),
                current_theme: data.theme,
                on_theme_change: move |theme| {
                    send_request(IpcRequest::SetTheme {
                        theme,
                        tz_offset_mins: local_tz_offset_mins(),
                    });
                },
                on_complete: move |(profile, theme)| {
                    send_request(IpcRequest::CompleteOnboarding {
                        profile,
                        theme,
                        tz_offset_mins: local_tz_offset_mins(),
                    });
                    active_tab.set(MainTab::Home);
                },
            }
        };
    }

    let active_profile = data
        .active_profile_id
        .as_ref()
        .and_then(|id| data.profiles.iter().find(|p| &p.id == id))
        .or_else(|| data.profiles.first())
        .cloned();

    let next_theme = match data.theme {
        ThemeDto::Light => ThemeDto::Dark,
        ThemeDto::Dark => ThemeDto::Light,
        ThemeDto::System => ThemeDto::Dark,
    };
    let theme_icon = match data.theme {
        ThemeDto::Light => DoodleIcon::Moon,
        ThemeDto::Dark => DoodleIcon::Sun,
        ThemeDto::System => DoodleIcon::Smartphone,
    };

    rsx! {
        div { class: "sp-app",
            // Top Header
            header { class: "sp-header",
                div { class: "sp-brand",
                    Icon { name: DoodleIcon::BrandWatch, size: 22 }
                    span { "ShiftPay" }
                }
                div { class: "sp-header-actions",
                    DoodleButton {
                        label: active_profile
                            .as_ref()
                            .map(|p| p.name.clone())
                            .unwrap_or_else(|| "Profile".into()),
                        variant: ButtonVariant::Ghost,
                        small: true,
                        icon: Some(DoodleIcon::Briefcase),
                        onclick: move |_| {
                            show_new_profile_form.set(false);
                            show_profile_sheet.set(true);
                        },
                    }
                    DoodleButton {
                        label: String::new(),
                        variant: ButtonVariant::Primary,
                        small: true,
                        icon: Some(theme_icon),
                        aria_label: Some("Toggle theme".into()),
                        onclick: move |_| {
                            send_request(IpcRequest::SetTheme {
                                theme: next_theme,
                                tz_offset_mins: local_tz_offset_mins(),
                            });
                        },
                    }
                }
            }

            if let Some(err) = error_banner() {
                div { class: "sp-error-banner", style: "margin-bottom: 12px;",
                    span { "{err}" }
                    button {
                        r#type: "button",
                        aria_label: "Dismiss error",
                        style: "background: none; border: none; color: #fff; cursor: pointer; display: inline-flex; padding: 2px;",
                        onclick: move |_| error_banner.set(None),
                        Icon { name: DoodleIcon::Close, size: 16 }
                    }
                }
            }

            // Active Tab Content
            match active_tab() {
                MainTab::Home => rsx! {
                    DashboardScreen {
                        data: data.clone(),
                        on_clock_in: move |notes| {
                            send_request(IpcRequest::ClockIn {
                                notes,
                                tz_offset_mins: local_tz_offset_mins(),
                            });
                        },
                        on_start_break: move |is_paid| {
                            send_request(IpcRequest::StartBreak {
                                is_paid,
                                tz_offset_mins: local_tz_offset_mins(),
                            });
                        },
                        on_end_break: move |_| {
                            send_request(IpcRequest::EndBreak {
                                tz_offset_mins: local_tz_offset_mins(),
                            });
                        },
                        on_clock_out: move |notes| {
                            send_request(IpcRequest::ClockOut {
                                notes,
                                tz_offset_mins: local_tz_offset_mins(),
                            });
                        },
                        on_cancel_active_shift: move |_| {
                            send_request(IpcRequest::CancelActiveShift {
                                reason: Some("Cancelled from dashboard".into()),
                                tz_offset_mins: local_tz_offset_mins(),
                            });
                        },
                        on_view_all_shifts: move |_| active_tab.set(MainTab::Shifts),
                    }
                },
                MainTab::Shifts => rsx! {
                    ShiftsScreen {
                        shifts: data.recent_shifts.clone(),
                        profiles: data.profiles.clone(),
                        active_profile_id: data.active_profile_id.clone(),
                        default_clock_in_local: data.default_clock_in_local.clone(),
                        default_clock_out_local: data.default_clock_out_local.clone(),
                        on_create_manual: move |input| {
                            send_request(IpcRequest::CreateManualShift {
                                input,
                                tz_offset_mins: local_tz_offset_mins(),
                            });
                        },
                        on_correct_shift: move |input| {
                            send_request(IpcRequest::CorrectShift {
                                input,
                                tz_offset_mins: local_tz_offset_mins(),
                            });
                        },
                        on_delete_shift: move |shift_id| {
                            send_request(IpcRequest::DeleteShift {
                                shift_id,
                                tz_offset_mins: local_tz_offset_mins(),
                            });
                        },
                    }
                },
                MainTab::PayCheck => rsx! {
                    PayEstimatorScreen {
                        active_profile: active_profile.clone(),
                        paycheck: data.paycheck.clone(),
                        paid_paychecks: data.paid_paychecks.clone(),
                        on_mark_paid: move |(filter, note)| {
                            send_request(IpcRequest::MarkPaycheckPaid {
                                filter,
                                note,
                                tz_offset_mins: local_tz_offset_mins(),
                            });
                        },
                        on_unmark_paid: move |payout_id| {
                            send_request(IpcRequest::UnmarkPaycheckPaid {
                                payout_id,
                                tz_offset_mins: local_tz_offset_mins(),
                            });
                        },
                    }
                },
                MainTab::Settings => rsx! {
                    SettingsScreen {
                        data: data.clone(),
                        on_theme_change: move |theme| {
                            send_request(IpcRequest::SetTheme {
                                theme,
                                tz_offset_mins: local_tz_offset_mins(),
                            });
                        },
                        on_select_profile: move |profile_id| {
                            send_request(IpcRequest::SelectActiveProfile {
                                profile_id,
                                tz_offset_mins: local_tz_offset_mins(),
                            });
                        },
                        on_open_new_profile: move |_| {
                            show_new_profile_form.set(true);
                            show_profile_sheet.set(true);
                        },
                    }
                },
            }

            DoodleBottomNav {
                active_tab: active_tab(),
                on_select: move |tab| active_tab.set(tab),
            }

            // Profile Switcher / New Profile Bottom Sheet
            if show_profile_sheet() {
                div {
                    class: "sp-sheet-backdrop",
                    onclick: move |_| show_profile_sheet.set(false),
                    div {
                        class: "sp-sheet sp-stack",
                        onclick: move |e| e.stop_propagation(),
                        div { class: "sp-row sp-row--between",
                            h3 { style: "margin: 0; font-size: 18px; font-weight: 900;",
                                if show_new_profile_form() { "New Work Profile" } else { "Switch Work Profile" }
                            }
                            DoodleButton {
                                label: String::new(),
                                variant: ButtonVariant::Ghost,
                                small: true,
                                icon: Some(DoodleIcon::Close),
                                aria_label: Some("Close sheet".into()),
                                onclick: move |_| show_profile_sheet.set(false),
                            }
                        }

                        if show_new_profile_form() {
                            ProfileFormFields {
                                presets: data.currency_presets.clone(),
                                submit_label: "Save Work Profile".to_string(),
                                on_submit: move |profile| {
                                    send_request(IpcRequest::CreateWorkProfile {
                                        profile,
                                        tz_offset_mins: local_tz_offset_mins(),
                                    });
                                    show_new_profile_form.set(false);
                                    show_profile_sheet.set(false);
                                },
                            }
                        } else {
                            for p in data.profiles.iter() {
                                {
                                    let pid = p.id.clone();
                                    let is_active = data.active_profile_id.as_deref() == Some(&p.id);
                                    rsx! {
                                        div {
                                            class: "doodle-card doodle-card--alt doodle-card--clickable",
                                            style: "padding: 12px;",
                                            onclick: move |_| {
                                                send_request(IpcRequest::SelectActiveProfile {
                                                    profile_id: pid.clone(),
                                                    tz_offset_mins: local_tz_offset_mins(),
                                                });
                                                show_profile_sheet.set(false);
                                            },
                                            div { class: "sp-row sp-row--between",
                                                div {
                                                    div { style: "font-weight: 900; font-size: 15px;", "{p.name}" }
                                                    div { style: "font-size: 12px; font-weight: 700; color: var(--ink-muted);",
                                                        "{p.formatted_hourly_rate}/hr • {p.currency_code}"
                                                    }
                                                }
                                                if is_active {
                                                    DoodleBadge { label: "Active".to_string(), tone: "mint".to_string() }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            DoodleButton {
                                label: "Add Another Work Profile".to_string(),
                                variant: ButtonVariant::Primary,
                                full_width: true,
                                icon: Some(DoodleIcon::Plus),
                                onclick: move |_| show_new_profile_form.set(true),
                            }
                        }
                    }
                }
            }
        }
    }
}
