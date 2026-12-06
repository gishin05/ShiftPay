use dioxus::prelude::*;
use shiftpay_ipc::{IpcRequest, IpcResponse, PayEstimateDto, PaycheckSummaryDto, WorkProfileDto};

use crate::bridge::{dispatch_ipc, format_hours_mins};
use crate::components::doodle::{ButtonVariant, DoodleBadge, DoodleButton};
use crate::components::icons::{DoodleIcon, Icon};
use crate::components::mascot::{MascotIllustration, TickyPose};

#[component]
pub fn PayEstimatorScreen(
    active_profile: Option<WorkProfileDto>,
    paycheck: PaycheckSummaryDto,
) -> Element {
    let mut mode = use_signal(|| 0usize); // 0 = Paycheck Slip, 1 = Quick Calculator
    let mut hours_input = use_signal(|| "9.5".to_string());
    let mut break_mins_input = use_signal(|| {
        active_profile
            .as_ref()
            .map(|p| p.default_unpaid_break_mins.to_string())
            .unwrap_or_else(|| "30".to_string())
    });
    let mut estimate = use_signal(|| Option::<PayEstimateDto>::None);
    let mut error_msg = use_signal(|| Option::<String>::None);

    let mut run_estimate = move || {
        let mins = break_mins_input().trim().parse::<u32>().unwrap_or(0);
        match dispatch_ipc(&IpcRequest::EstimateEarnings {
            hours: hours_input(),
            unpaid_break_mins: mins,
        }) {
            IpcResponse::Estimate(est) => {
                error_msg.set(None);
                estimate.set(Some(est));
            }
            IpcResponse::Error { message } => error_msg.set(Some(message)),
            _ => {}
        }
    };

    rsx! {
        div { class: "sp-stack sp-fade-up",
            div { class: "sp-row sp-row--between",
                h2 { style: "margin: 0; font-size: 20px; font-weight: 900;", "Pay Check" }
                if let Some(p) = &active_profile {
                    DoodleBadge { label: format!("{}/hr", p.formatted_hourly_rate), tone: "sun".to_string() }
                }
            }

            div { class: "sp-chips",
                button {
                    r#type: "button",
                    class: if mode() == 0 { "sp-chip sp-chip--active" } else { "sp-chip" },
                    onclick: move |_| mode.set(0),
                    Icon { name: DoodleIcon::Ledger, size: 15 }
                    span { "Paycheck Slip" }
                }
                button {
                    r#type: "button",
                    class: if mode() == 1 { "sp-chip sp-chip--active" } else { "sp-chip" },
                    onclick: move |_| mode.set(1),
                    Icon { name: DoodleIcon::Calculator, size: 15 }
                    span { "Quick Calculator" }
                }
            }

            if mode() == 0 {
                // Verified Paycheck Breakdown Card
                div { class: "doodle-card doodle-card--alt sp-stack",
                    div { class: "sp-row", style: "justify-content: space-between;",
                        div {
                            div { style: "font-weight: 900; font-size: 16px;", "Paycheck Breakdown" }
                            div { style: "font-size: 12px; font-weight: 800; color: var(--ink-muted);",
                                "{paycheck.period_label}"
                            }
                            div { style: "font-size: 12px; font-weight: 700; color: var(--ink-muted); margin-top: 2px;",
                                "{paycheck.shift_count} shifts • {paycheck.profile_name}"
                            }
                        }
                        MascotIllustration { pose: TickyPose::Calc, size: 72 }
                    }

                    div { class: "sp-stack", style: "gap: 8px; padding-top: 4px;",
                        div { class: "sp-row sp-row--between",
                            span { "Total Worked Time" }
                            strong { class: "tabular", "{format_hours_mins(paycheck.worked_seconds)}" }
                        }
                        div { class: "sp-row sp-row--between",
                            span { "Regular ({format_hours_mins(paycheck.regular_seconds)})" }
                            strong { class: "tabular", "{paycheck.formatted_regular_pay}" }
                        }
                        div { class: "sp-row sp-row--between",
                            span { "Overtime ({format_hours_mins(paycheck.overtime_seconds)})" }
                            strong { class: "tabular", "{paycheck.formatted_overtime_pay}" }
                        }
                        div { class: "sp-row sp-row--between", style: "border-top: 2.5px dashed var(--border-ink); padding-top: 10px;",
                            strong { style: "font-size: 16px;", "Total Pay" }
                            strong { class: "tabular", style: "font-size: 24px;", "{paycheck.formatted_total_pay}" }
                        }
                    }
                }

                // Itemized Per-Shift Date & Time Breakdown
                div { class: "doodle-card sp-stack",
                    div { class: "sp-row sp-row--between",
                        div { style: "font-weight: 900; font-size: 16px;", "Shifts in This Paycheck" }
                        DoodleBadge {
                            label: format!("{} logged", paycheck.shift_count),
                            tone: "sky".to_string(),
                        }
                    }

                    if paycheck.shifts.is_empty() {
                        div { style: "text-align: center; padding: 10px 4px; color: var(--ink-muted); font-weight: 700; font-size: 13px;",
                            "Clock in and complete a shift on Home to see each shift's date, total time, and pay here."
                        }
                    } else {
                        div { class: "sp-slip-list",
                            div { class: "sp-slip-head",
                                span { "Date" }
                                span { style: "text-align: right;", "Hours" }
                                span { style: "text-align: right; min-width: 76px;", "Pay" }
                            }
                            for line in paycheck.shifts.iter() {
                                div { class: "sp-slip-row",
                                    div {
                                        div { class: "sp-slip-date", "{line.date_label}" }
                                        div { class: "sp-slip-time", "{line.time_range_label}" }
                                    }
                                    div { class: "sp-slip-hrs tabular",
                                        div { "{format_hours_mins(line.worked_seconds)}" }
                                        if line.overtime_seconds > 0 {
                                            div { class: "sp-slip-ot", "+{format_hours_mins(line.overtime_seconds)} OT" }
                                        }
                                    }
                                    div { class: "sp-slip-pay tabular", "{line.formatted_pay}" }
                                }
                            }
                        }
                    }
                }
            } else {
                div { class: "doodle-card doodle-card--alt sp-row", style: "justify-content: space-between;",
                    div {
                        div { style: "font-weight: 900; font-size: 16px;", "What-If Shift Calculator" }
                        div { style: "font-size: 13px; font-weight: 700; color: var(--ink-muted);",
                            "Enter hours and break time to preview what you'll earn."
                        }
                    }
                    MascotIllustration { pose: TickyPose::Calc, size: 84 }
                }

                if let Some(err) = error_msg() {
                    div { class: "sp-error-banner", span { "{err}" } }
                }

                div { class: "doodle-card sp-stack",
                    div { class: "sp-grid-2",
                        div { class: "doodle-field",
                            label { class: "doodle-label", "Gross Shift Hours" }
                            input {
                                class: "doodle-input tabular",
                                r#type: "number",
                                step: "0.25",
                                value: "{hours_input}",
                                oninput: move |e| hours_input.set(e.value()),
                            }
                        }
                        div { class: "doodle-field",
                            label { class: "doodle-label", "Unpaid Break (mins)" }
                            input {
                                class: "doodle-input tabular",
                                r#type: "number",
                                value: "{break_mins_input}",
                                oninput: move |e| break_mins_input.set(e.value()),
                            }
                        }
                    }

                    DoodleButton {
                        label: "Calculate Exact Pay".to_string(),
                        variant: ButtonVariant::Primary,
                        full_width: true,
                        icon: Some(DoodleIcon::Calculator),
                        onclick: move |_| run_estimate(),
                    }
                }

                if let Some(est) = estimate() {
                    div { class: "doodle-card doodle-card--alt sp-stack",
                        div { class: "sp-row sp-row--between",
                            span { "Net Worked Time" }
                            strong { class: "tabular", "{format_hours_mins(est.worked_seconds)}" }
                        }
                        div { class: "sp-row sp-row--between",
                            span { "Regular ({format_hours_mins(est.regular_seconds)})" }
                            strong { class: "tabular", "{est.formatted_regular_pay}" }
                        }
                        div { class: "sp-row sp-row--between",
                            span { "Overtime ({format_hours_mins(est.overtime_seconds)})" }
                            strong { class: "tabular", "{est.formatted_overtime_pay}" }
                        }
                        div { class: "sp-row sp-row--between", style: "border-top: 2.5px dashed var(--border-ink); padding-top: 10px;",
                            strong { style: "font-size: 16px;", "Estimated Total" }
                            strong { class: "tabular", style: "font-size: 24px;", "{est.formatted_total_pay}" }
                        }
                    }
                }
            }
        }
    }
}
