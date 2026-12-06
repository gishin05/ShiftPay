use dioxus::prelude::*;
use shiftpay_ipc::AppBootstrapDto;

use crate::bridge::{format_hms, format_hours_mins};
use crate::components::doodle::{ButtonVariant, DoodleBadge, DoodleButton, DoodleStatTile};
use crate::components::icons::{DoodleIcon, Icon};
use crate::components::mascot::{MascotIllustration, TickyPose};

#[component]
pub fn DashboardScreen(
    data: AppBootstrapDto,
    on_clock_in: EventHandler<Option<String>>,
    on_start_break: EventHandler<bool>,
    on_end_break: EventHandler<()>,
    on_clock_out: EventHandler<Option<String>>,
    on_cancel_active_shift: EventHandler<()>,
    on_view_all_shifts: EventHandler<()>,
) -> Element {
    let mut shift_note = use_signal(String::new);
    let mut confirm_cancel = use_signal(|| false);

    let active_profile = data
        .active_profile_id
        .as_ref()
        .and_then(|id| data.profiles.iter().find(|p| &p.id == id))
        .or_else(|| data.profiles.first());

    let (hero_pose, status_label, status_tone) = match &data.active_shift {
        Some(s) if s.status == "on_break" => (
            TickyPose::Break,
            if s.on_break_is_paid == Some(true) {
                "On Paid Break"
            } else {
                "On Unpaid Break"
            },
            "amber",
        ),
        Some(_) => (TickyPose::Working, "On Duty • Live", "mint"),
        None => (TickyPose::Break, "Off Clock • Ready", "ghost"),
    };

    rsx! {
        div { class: "sp-stack sp-fade-up",
            // Hero Shift Card
            div { class: "doodle-card doodle-card--alt sp-stack",
                div { class: "sp-row sp-row--between",
                    div { class: "sp-row", style: "gap: 6px; flex-wrap: wrap;",
                        DoodleBadge { label: status_label.to_string(), tone: status_tone.to_string() }
                        if data.active_shift.as_ref().is_some_and(|s| s.is_overnight) {
                            DoodleBadge { label: "Overnight".to_string(), tone: "sky".to_string() }
                        }
                    }
                    if let Some(p) = active_profile {
                        DoodleBadge {
                            label: format!("{}/hr", p.formatted_hourly_rate),
                            tone: "sky".to_string(),
                        }
                    }
                }

                div { class: "sp-row", style: "justify-content: space-between; align-items: center;",
                    div { style: "flex: 1;",
                        if let Some(active) = &data.active_shift {
                            div { style: "font-size: 13px; font-weight: 800; color: var(--ink-muted);",
                                "Clocked in at {active.clock_in_local_display} • {active.profile_name}"
                            }
                            div { class: "sp-hero-timer tabular",
                                "{format_hms(active.worked_seconds)}"
                            }
                            div { class: "sp-hero-pay tabular",
                                "Accrued: {active.formatted_live_pay}"
                            }
                            if active.status == "on_break" {
                                div { class: "sp-break-timer-pill tabular",
                                    Icon { name: DoodleIcon::Coffee, size: 14 }
                                    span { "Break: {format_hms(active.active_break_seconds)}" }
                                }
                            } else if active.unpaid_break_seconds > 0 || active.paid_break_seconds > 0 {
                                div { style: "font-size: 12px; font-weight: 700; color: var(--ink-muted); margin-top: 4px;",
                                    "Breaks: {format_hours_mins(active.unpaid_break_seconds)} unpaid • {format_hours_mins(active.paid_break_seconds)} paid"
                                }
                            }
                        } else {
                            div { style: "font-size: 13px; font-weight: 800; color: var(--ink-muted);",
                                if let Some(p) = active_profile {
                                    "Ready to punch in for {p.name}"
                                } else {
                                    "No work profile selected"
                                }
                            }
                            div { class: "sp-hero-timer tabular", "00:00:00" }
                            div { style: "font-size: 13px; font-weight: 700; color: var(--ink-muted);",
                                "Tap Clock In below whenever your shift begins."
                            }
                        }
                    }
                    MascotIllustration { pose: hero_pose, size: 104 }
                }

                if let Some(active) = &data.active_shift {
                    {
                        let target = active.regular_target_seconds.max(1);
                        let pct = ((active.worked_seconds * 100) / target).clamp(0, 100);
                        let is_ot = active.overtime_seconds > 0;
                        let fill_cls = if is_ot {
                            "sp-shift-progress-fill sp-shift-progress-fill--ot"
                        } else {
                            "sp-shift-progress-fill"
                        };
                        let right_text = if is_ot {
                            format!("Overtime +{}", format_hours_mins(active.overtime_seconds))
                        } else {
                            format!("Goal {}", format_hours_mins(target))
                        };
                        rsx! {
                            div { class: "sp-shift-progress-wrap",
                                div { class: "sp-shift-progress-meta tabular",
                                    span { "Regular Hours ({pct}%)" }
                                    span { "{right_text}" }
                                }
                                div { class: "sp-shift-progress",
                                    div { class: "{fill_cls}", style: "width: {pct}%;" }
                                }
                            }
                        }
                    }

                    if !active.breaks.is_empty() {
                        div { class: "sp-break-list",
                            for brk in active.breaks.iter() {
                                div { class: "sp-row sp-row--between tabular",
                                    span {
                                        "{brk.time_range_label} • "
                                        if brk.is_paid { "Paid" } else { "Unpaid" }
                                    }
                                    span { "{format_hours_mins(brk.duration_seconds)}" }
                                }
                            }
                        }
                    }
                }

                if data.active_shift.is_none() {
                    input {
                        class: "doodle-input",
                        placeholder: "Optional shift note (e.g. Opening shift)",
                        value: "{shift_note}",
                        oninput: move |e| shift_note.set(e.value()),
                    }
                    DoodleButton {
                        label: "Clock In Now".to_string(),
                        variant: ButtonVariant::Mint,
                        full_width: true,
                        icon: Some(DoodleIcon::Clock),
                        onclick: move |_| {
                            let n = shift_note();
                            let opt = if n.trim().is_empty() { None } else { Some(n) };
                            shift_note.set(String::new());
                            confirm_cancel.set(false);
                            on_clock_in.call(opt);
                        },
                    }
                } else if let Some(active) = &data.active_shift {
                    if active.status == "on_break" {
                        div { class: "sp-grid-2",
                            DoodleButton {
                                label: "Resume Work".to_string(),
                                variant: ButtonVariant::Mint,
                                full_width: true,
                                icon: Some(DoodleIcon::Play),
                                onclick: move |_| on_end_break.call(()),
                            }
                            DoodleButton {
                                label: "Clock Out".to_string(),
                                variant: ButtonVariant::Coral,
                                full_width: true,
                                icon: Some(DoodleIcon::Stop),
                                onclick: move |_| {
                                    let n = shift_note();
                                    let opt = if n.trim().is_empty() { None } else { Some(n) };
                                    shift_note.set(String::new());
                                    confirm_cancel.set(false);
                                    on_clock_out.call(opt);
                                },
                            }
                        }
                    } else {
                        div { class: "sp-grid-2",
                            DoodleButton {
                                label: "Unpaid Break".to_string(),
                                variant: ButtonVariant::Amber,
                                full_width: true,
                                icon: Some(DoodleIcon::Coffee),
                                onclick: move |_| on_start_break.call(false),
                            }
                            DoodleButton {
                                label: "Paid Break".to_string(),
                                variant: ButtonVariant::Sky,
                                full_width: true,
                                icon: Some(DoodleIcon::TeaLeaf),
                                onclick: move |_| on_start_break.call(true),
                            }
                        }
                        input {
                            class: "doodle-input",
                            placeholder: "Closing note (optional)",
                            value: "{shift_note}",
                            oninput: move |e| shift_note.set(e.value()),
                        }
                        DoodleButton {
                            label: "Clock Out & Save Shift".to_string(),
                            variant: ButtonVariant::Coral,
                            full_width: true,
                            icon: Some(DoodleIcon::Stop),
                            onclick: move |_| {
                                let n = shift_note();
                                let opt = if n.trim().is_empty() { None } else { Some(n) };
                                shift_note.set(String::new());
                                confirm_cancel.set(false);
                                on_clock_out.call(opt);
                            },
                        }
                    }

                    if confirm_cancel() {
                        div { class: "sp-grid-2",
                            DoodleButton {
                                label: "Keep Shift".to_string(),
                                variant: ButtonVariant::Ghost,
                                small: true,
                                full_width: true,
                                onclick: move |_| confirm_cancel.set(false),
                            }
                            DoodleButton {
                                label: "Confirm Cancel".to_string(),
                                variant: ButtonVariant::Coral,
                                small: true,
                                full_width: true,
                                icon: Some(DoodleIcon::Trash),
                                onclick: move |_| {
                                    confirm_cancel.set(false);
                                    shift_note.set(String::new());
                                    on_cancel_active_shift.call(());
                                },
                            }
                        }
                    } else {
                        DoodleButton {
                            label: "Cancel Mistaken Clock-In".to_string(),
                            variant: ButtonVariant::Ghost,
                            small: true,
                            full_width: true,
                            onclick: move |_| confirm_cancel.set(true),
                        }
                    }
                }
            }

            // 2x2 Summary Grid
            div { class: "sp-grid-2",
                DoodleStatTile {
                    label: "Today's Pay".to_string(),
                    value: data.metrics.formatted_today_pay.clone(),
                }
                DoodleStatTile {
                    label: "Total Logged".to_string(),
                    value: data.metrics.formatted_total_pay.clone(),
                    alt: true,
                }
                DoodleStatTile {
                    label: "Hours Worked".to_string(),
                    value: format_hours_mins(data.metrics.total_worked_seconds),
                    alt: true,
                }
                DoodleStatTile {
                    label: "Overtime".to_string(),
                    value: format_hours_mins(data.metrics.total_overtime_seconds),
                }
            }

            // Recent Shifts Preview
            div { class: "doodle-card sp-stack",
                div { class: "sp-row sp-row--between",
                    h3 { style: "margin: 0; font-size: 16px; font-weight: 900;", "Recent Shifts" }
                    if !data.recent_shifts.is_empty() {
                        DoodleButton {
                            label: "View All".to_string(),
                            variant: ButtonVariant::Ghost,
                            small: true,
                            trailing_icon: Some(DoodleIcon::ArrowRight),
                            onclick: move |_| on_view_all_shifts.call(()),
                        }
                    }
                }

                if data.recent_shifts.is_empty() {
                    div { style: "text-align: center; padding: 10px 4px; color: var(--ink-muted); font-weight: 700; font-size: 14px;",
                        "No completed shifts yet — tap Clock In above to record your first shift!"
                    }
                } else {
                    for s in data.recent_shifts.iter().take(3) {
                        div {
                            class: "doodle-card doodle-card--alt",
                            style: "padding: 12px;",
                            div { class: "sp-row sp-row--between",
                                div {
                                    div { style: "font-weight: 900; font-size: 14px;", "{s.profile_name}" }
                                    div { style: "font-size: 12px; font-weight: 700; color: var(--ink-muted);",
                                        "{s.date_label} • {s.time_range_label}"
                                    }
                                }
                                div { style: "text-align: right;",
                                    div { class: "tabular", style: "font-weight: 900; font-size: 16px;",
                                        "{s.formatted_total_pay}"
                                    }
                                    div { class: "tabular", style: "font-size: 11px; font-weight: 800; color: var(--ink-muted);",
                                        "{format_hours_mins(s.worked_seconds)}"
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
