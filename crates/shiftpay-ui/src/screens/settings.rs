use dioxus::prelude::*;
use shiftpay_ipc::{AppBootstrapDto, ThemeDto};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use crate::bridge::{
    check_for_updates, download_and_install_update, get_app_info, get_update_state,
    install_downloaded_update, open_external_url,
};
use crate::components::doodle::{ButtonVariant, DoodleBadge, DoodleButton};
use crate::components::icons::{DoodleIcon, Icon};

#[component]
pub fn SettingsScreen(
    data: AppBootstrapDto,
    on_theme_change: EventHandler<ThemeDto>,
    on_select_profile: EventHandler<String>,
    on_open_new_profile: EventHandler<()>,
) -> Element {
    let app_info = use_signal(get_app_info);
    let mut update_state = use_signal(get_update_state);
    let mut show_whats_new = use_signal(|| false);

    use_effect(move || {
        if let Some(window) = web_sys::window() {
            let cb = Closure::wrap(Box::new(move || {
                update_state.set(get_update_state());
            }) as Box<dyn FnMut()>);
            let _ = window.add_event_listener_with_callback(
                "shiftpay-update-sync",
                cb.as_ref().unchecked_ref(),
            );
            cb.forget();
        }
    });

    let info = app_info();
    let upd = update_state();

    let (status_badge_label, status_badge_tone) = match upd.stage.as_str() {
        "checking" => ("Checking...".to_string(), "amber"),
        "up_to_date" => ("Up to Date".to_string(), "mint"),
        "available" => (format!("v{} Ready", upd.latest_version), "mint"),
        "downloading" => (format!("{}%", upd.download_progress), "amber"),
        "downloaded" => ("Install Ready".to_string(), "mint"),
        "permission_needed" => ("Allow Install".to_string(), "amber"),
        "installing" => ("Installing...".to_string(), "mint"),
        "error" => ("Retry".to_string(), "coral"),
        _ => ("Check".to_string(), "ghost"),
    };

    let show_update_panel = matches!(
        upd.stage.as_str(),
        "available" | "downloading" | "downloaded" | "permission_needed" | "installing" | "error"
    );

    let size_label = if upd.apk_size_bytes > 0 {
        let mb = (upd.apk_size_bytes as f64) / (1024.0 * 1024.0);
        format!("{mb:.1} MB")
    } else {
        String::new()
    };

    let github_url_for_dev = info.github_url.clone();
    let releases_url_for_sheet = info.releases_url.clone();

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

            // About & In-App Updater Card
            div { class: "doodle-card sp-stack",
                div { class: "sp-row sp-row--between",
                    div { class: "sp-row",
                        Icon { name: DoodleIcon::Info, size: 18 }
                        span { style: "font-weight: 900; font-size: 16px;", "About" }
                    }
                    DoodleBadge { label: format!("v{}", info.version_name), tone: "ghost".to_string() }
                }

                div { class: "sp-about-list",
                    // Version Row
                    div { class: "sp-about-row",
                        div { class: "sp-row", style: "gap: 10px;",
                            div { class: "sp-about-icon",
                                Icon { name: DoodleIcon::BrandWatch, size: 16 }
                            }
                            div {
                                div { style: "font-weight: 900; font-size: 14px;", "Version" }
                                div { style: "font-size: 12px; font-weight: 700; color: var(--ink-muted);",
                                    "v{info.version_name} (Build {info.version_code}) • Pure Rust Core"
                                }
                            }
                        }
                    }

                    // Check for Updates Row
                    button {
                        r#type: "button",
                        class: "sp-about-row sp-about-row--clickable",
                        onclick: move |_| {
                            update_state.set(check_for_updates());
                        },
                        div { class: "sp-row", style: "gap: 10px; min-width: 0; flex: 1;",
                            div { class: "sp-about-icon",
                                Icon { name: DoodleIcon::Refresh, size: 16 }
                            }
                            div { style: "text-align: left; min-width: 0;",
                                div { style: "font-weight: 900; font-size: 14px;", "Check for Updates" }
                                div { style: "font-size: 12px; font-weight: 700; color: var(--ink-muted);",
                                    "{upd.message}"
                                }
                            }
                        }
                        DoodleBadge { label: status_badge_label, tone: status_badge_tone.to_string() }
                    }

                    if show_update_panel {
                        div { class: "doodle-card doodle-card--alt sp-stack", style: "padding: 12px; gap: 8px;",
                            if upd.stage == "available" {
                                div { class: "sp-row sp-row--between",
                                    strong { style: "font-size: 14px;", "ShiftPay v{upd.latest_version}" }
                                    if !size_label.is_empty() {
                                        span { style: "font-size: 12px; font-weight: 800; color: var(--ink-muted);", "{size_label}" }
                                    }
                                }
                                if !upd.release_notes.is_empty() {
                                    div { style: "font-size: 12px; font-weight: 700; color: var(--ink-muted); white-space: pre-line; max-height: 110px; overflow-y: auto;",
                                        "{upd.release_notes}"
                                    }
                                }
                                DoodleButton {
                                    label: "Download & Update".to_string(),
                                    variant: ButtonVariant::Mint,
                                    full_width: true,
                                    small: true,
                                    icon: Some(DoodleIcon::Download),
                                    onclick: move |_| {
                                        update_state.set(download_and_install_update());
                                    },
                                }
                            } else if upd.stage == "downloading" {
                                div { class: "sp-row sp-row--between",
                                    strong { style: "font-size: 13px;", "Downloading v{upd.latest_version}..." }
                                    span { class: "tabular", style: "font-size: 12px; font-weight: 900;", "{upd.download_progress}%" }
                                }
                                div { class: "sp-meter-track",
                                    div {
                                        class: "sp-meter-fill",
                                        style: format!("width: {}%;", upd.download_progress.min(100)),
                                    }
                                }
                            } else if upd.stage == "downloaded" || upd.stage == "permission_needed" || upd.stage == "installing" {
                                div { style: "font-size: 12px; font-weight: 800; color: var(--ink-muted);",
                                    "{upd.message}"
                                }
                                DoodleButton {
                                    label: if upd.stage == "permission_needed" {
                                        "Allow & Install Update".to_string()
                                    } else {
                                        "Install Update".to_string()
                                    },
                                    variant: ButtonVariant::Mint,
                                    full_width: true,
                                    small: true,
                                    icon: Some(DoodleIcon::Download),
                                    onclick: move |_| {
                                        update_state.set(install_downloaded_update());
                                    },
                                }
                            } else if upd.stage == "error" {
                                div { style: "font-size: 12px; font-weight: 800; color: var(--accent-coral);",
                                    "{upd.message}"
                                }
                                DoodleButton {
                                    label: "Try Again".to_string(),
                                    variant: ButtonVariant::Primary,
                                    full_width: true,
                                    small: true,
                                    icon: Some(DoodleIcon::Refresh),
                                    onclick: move |_| {
                                        update_state.set(check_for_updates());
                                    },
                                }
                            }
                        }
                    }

                    // What's New Row
                    button {
                        r#type: "button",
                        class: "sp-about-row sp-about-row--clickable",
                        onclick: move |_| show_whats_new.set(true),
                        div { class: "sp-row", style: "gap: 10px;",
                            div { class: "sp-about-icon",
                                Icon { name: DoodleIcon::Sparkles, size: 16 }
                            }
                            div { style: "text-align: left;",
                                div { style: "font-weight: 900; font-size: 14px;", "What's New" }
                                div { style: "font-size: 12px; font-weight: 700; color: var(--ink-muted);",
                                    "See recent features & improvements"
                                }
                            }
                        }
                        Icon { name: DoodleIcon::ArrowRight, size: 16 }
                    }

                    // Developer Row
                    button {
                        r#type: "button",
                        class: "sp-about-row sp-about-row--clickable",
                        onclick: move |_| open_external_url(&github_url_for_dev),
                        div { class: "sp-row", style: "gap: 10px;",
                            div { class: "sp-about-icon",
                                Icon { name: DoodleIcon::Code, size: 16 }
                            }
                            div { style: "text-align: left;",
                                div { style: "font-weight: 900; font-size: 14px;", "Developer" }
                                div { style: "font-size: 12px; font-weight: 700; color: var(--ink-muted);",
                                    "{info.developer}"
                                }
                            }
                        }
                        div { class: "sp-row", style: "gap: 6px;",
                            DoodleBadge { label: "GitHub".to_string(), tone: "ghost".to_string() }
                            Icon { name: DoodleIcon::ExternalLink, size: 15 }
                        }
                    }
                }
            }
        }

        // What's New Bottom Sheet
        if show_whats_new() {
            div {
                class: "sp-sheet-backdrop",
                onclick: move |_| show_whats_new.set(false),
                div {
                    class: "sp-sheet sp-stack",
                    onclick: move |e| e.stop_propagation(),
                    div { class: "sp-row sp-row--between",
                        div { class: "sp-row",
                            Icon { name: DoodleIcon::Sparkles, size: 18 }
                            h3 { style: "margin: 0; font-size: 18px; font-weight: 900;", "What's New" }
                        }
                        DoodleButton {
                            label: String::new(),
                            variant: ButtonVariant::Ghost,
                            small: true,
                            icon: Some(DoodleIcon::Close),
                            aria_label: Some("Close What's New".into()),
                            onclick: move |_| show_whats_new.set(false),
                        }
                    }

                    div { class: "sp-changelog-box sp-stack",
                        div { class: "sp-row sp-row--between",
                            strong { style: "font-size: 15px;", "v{info.version_name}" }
                            DoodleBadge { label: "Current".to_string(), tone: "mint".to_string() }
                        }
                        ul { style: "margin: 0; padding-left: 18px; font-size: 13px; font-weight: 700; line-height: 1.5;",
                            li { "Streamlined Pay Check with a Calendar-icon custom date filter." }
                            li { "Added upper-right 3-dots icon-only menu on Paycheck Breakdown (Mark as Paid, Save Excel, Share Excel)." }
                            li { "Simplified offline .xlsx export to show only shift records and the TOTAL row." }
                            li { "Grouped Shift Ledger into collapsible Month & Year dropdowns." }
                        }
                    }

                    div { class: "sp-changelog-box sp-stack",
                        strong { style: "font-size: 14px;", "v0.4.0" }
                        ul { style: "margin: 0; padding-left: 18px; font-size: 13px; font-weight: 700; line-height: 1.5;",
                            li { "Added Pay Check date & cutoff filters (All Unpaid, 1st–15th, 16th–End, This Week, This Month, Custom Dates)." }
                            li { "Added 100% offline Excel (.xlsx) Paycheck Slip export & share with itemized shifts and totals." }
                            li { "Added Mark as Paid workflow, Paid History tab, shift edit/delete locks, and Unmark Paid." }
                        }
                    }

                    div { class: "sp-changelog-box sp-stack",
                        strong { style: "font-size: 14px;", "v0.3.2" }
                        ul { style: "margin: 0; padding-left: 18px; font-size: 13px; font-weight: 700; line-height: 1.5;",
                            li { "Added Settings → About with Version, Check for Updates, What's New, and Developer (Xezar)." }
                            li { "Added in-app APK updater for GitHub Releases with progress bar & package installer." }
                            li { "Removed Skip Intro button so the splash screen acts cleanly as a brief loader." }
                        }
                    }

                    div { class: "sp-changelog-box sp-stack",
                        strong { style: "font-size: 14px;", "v0.3.1" }
                        ul { style: "margin: 0; padding-left: 18px; font-size: 13px; font-weight: 700; line-height: 1.5;",
                            li { "Persistent Notification Control Panel while clocked in (survives recent-apps swipe)." }
                            li { "Quick actions for Unpaid Break, Paid Break, Resume Work, and Clock Out." }
                        }
                    }

                    div { class: "sp-changelog-box sp-stack",
                        strong { style: "font-size: 14px;", "v0.3.0" }
                        ul { style: "margin: 0; padding-left: 18px; font-size: 13px; font-weight: 700; line-height: 1.5;",
                            li { "Phase 3 Timekeeping Engine: Break Timer, Regular/Overtime progress bar, overnight shifts, manual shifts & attendance edits." }
                            li { "Compact 3-column Pay Check shift slip with dates, total time, and hourly rate." }
                        }
                    }

                    DoodleButton {
                        label: "View Releases on GitHub".to_string(),
                        variant: ButtonVariant::Primary,
                        full_width: true,
                        icon: Some(DoodleIcon::ExternalLink),
                        onclick: move |_| open_external_url(&releases_url_for_sheet),
                    }
                }
            }
        }
    }
}
