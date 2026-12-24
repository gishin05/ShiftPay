use dioxus::prelude::*;
use shiftpay_ipc::{
    IpcRequest, IpcResponse, PaidPaycheckDto, PayEstimateDto, PaycheckFilterInput,
    PaycheckFilterPresetDto, PaycheckSummaryDto, WorkProfileDto,
};

use crate::bridge::{
    dispatch_ipc, format_hours_mins, local_tz_offset_mins, save_excel_file, share_excel_file,
};
use crate::components::doodle::{ButtonVariant, DoodleBadge, DoodleButton};
use crate::components::icons::{DoodleIcon, Icon};
use crate::components::mascot::{MascotIllustration, TickyPose};

#[component]
pub fn PayEstimatorScreen(
    active_profile: Option<WorkProfileDto>,
    paycheck: PaycheckSummaryDto,
    paid_paychecks: Vec<PaidPaycheckDto>,
    on_mark_paid: EventHandler<(PaycheckFilterInput, String)>,
    on_unmark_paid: EventHandler<String>,
) -> Element {
    let mut mode = use_signal(|| 0usize); // 0 = Paycheck Slip, 1 = Paid History, 2 = Quick Calculator
    let mut selected_preset = use_signal(|| PaycheckFilterPresetDto::AllUnpaid);
    let mut custom_from = use_signal(String::new);
    let mut custom_to = use_signal(String::new);
    let mut filtered_view = use_signal(|| Option::<PaycheckSummaryDto>::None);

    let mut show_mark_paid_sheet = use_signal(|| false);
    let mut payout_note = use_signal(String::new);
    let mut confirm_unmark_id = use_signal(|| Option::<String>::None);
    let mut expanded_paid_id = use_signal(|| Option::<String>::None);

    // Quick Calculator state
    let mut hours_input = use_signal(|| "9.5".to_string());
    let mut break_mins_input = use_signal(|| {
        active_profile
            .as_ref()
            .map(|p| p.default_unpaid_break_mins.to_string())
            .unwrap_or_else(|| "30".to_string())
    });
    let mut estimate = use_signal(|| Option::<PayEstimateDto>::None);
    let mut error_msg = use_signal(|| Option::<String>::None);

    let current_filter = move || PaycheckFilterInput {
        preset: selected_preset(),
        date_from: if selected_preset() == PaycheckFilterPresetDto::Custom {
            let v = custom_from().trim().to_string();
            if v.is_empty() { None } else { Some(v) }
        } else {
            None
        },
        date_to: if selected_preset() == PaycheckFilterPresetDto::Custom {
            let v = custom_to().trim().to_string();
            if v.is_empty() { None } else { Some(v) }
        } else {
            None
        },
    };

    let mut apply_filter = move |preset: PaycheckFilterPresetDto, from: String, to: String| {
        selected_preset.set(preset);
        if preset == PaycheckFilterPresetDto::AllUnpaid {
            error_msg.set(None);
            filtered_view.set(None);
            return;
        }
        let filter = PaycheckFilterInput {
            preset,
            date_from: if preset == PaycheckFilterPresetDto::Custom && !from.trim().is_empty() {
                Some(from.trim().to_string())
            } else {
                None
            },
            date_to: if preset == PaycheckFilterPresetDto::Custom && !to.trim().is_empty() {
                Some(to.trim().to_string())
            } else {
                None
            },
        };
        match dispatch_ipc(&IpcRequest::QueryPaycheck {
            filter,
            tz_offset_mins: local_tz_offset_mins(),
        }) {
            IpcResponse::PaycheckView(summary) => {
                error_msg.set(None);
                filtered_view.set(Some(summary));
            }
            IpcResponse::Error { message } => error_msg.set(Some(message)),
            _ => {}
        }
    };

    let mut export_excel = move |filter: Option<PaycheckFilterInput>, payout_id: Option<String>, share: bool| {
        match dispatch_ipc(&IpcRequest::ExportPaycheckXlsx {
            filter,
            payout_id,
            tz_offset_mins: local_tz_offset_mins(),
        }) {
            IpcResponse::PaycheckExcel(excel) => {
                error_msg.set(None);
                if share {
                    share_excel_file(&excel.filename, &excel.base64_content);
                } else {
                    save_excel_file(&excel.filename, &excel.base64_content);
                }
            }
            IpcResponse::Error { message } => error_msg.set(Some(message)),
            _ => {}
        }
    };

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

    let displayed_paycheck = if selected_preset() == PaycheckFilterPresetDto::AllUnpaid {
        paycheck.clone()
    } else {
        filtered_view().unwrap_or_else(|| paycheck.clone())
    };

    let presets = [
        (PaycheckFilterPresetDto::AllUnpaid, "All Unpaid"),
        (PaycheckFilterPresetDto::FirstHalf, "1st–15th"),
        (PaycheckFilterPresetDto::SecondHalf, "16th–End"),
        (PaycheckFilterPresetDto::ThisWeek, "This Week"),
        (PaycheckFilterPresetDto::ThisMonth, "This Month"),
        (PaycheckFilterPresetDto::Custom, "Custom Dates"),
    ];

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
                    Icon { name: DoodleIcon::Check, size: 15 }
                    span {
                        if paid_paychecks.is_empty() {
                            "Paid History"
                        } else {
                            "Paid ({paid_paychecks.len()})"
                        }
                    }
                }
                button {
                    r#type: "button",
                    class: if mode() == 2 { "sp-chip sp-chip--active" } else { "sp-chip" },
                    onclick: move |_| mode.set(2),
                    Icon { name: DoodleIcon::Calculator, size: 15 }
                    span { "Calculator" }
                }
            }

            if let Some(err) = error_msg() {
                div { class: "sp-error-banner", span { "{err}" } }
            }

            if mode() == 0 {
                // Cutoff & Date Filter Chips
                div { class: "sp-chip-row",
                    for (preset, label) in presets {
                        button {
                            r#type: "button",
                            class: if selected_preset() == preset {
                                "sp-filter-chip sp-filter-chip--active"
                            } else {
                                "sp-filter-chip"
                            },
                            onclick: move |_| apply_filter(preset, custom_from(), custom_to()),
                            Icon { name: DoodleIcon::Calendar, size: 13 }
                            span { "{label}" }
                        }
                    }
                }

                if selected_preset() == PaycheckFilterPresetDto::Custom {
                    div { class: "doodle-card sp-grid-2",
                        div { class: "doodle-field",
                            label { class: "doodle-label", "From Date" }
                            input {
                                class: "doodle-input",
                                r#type: "date",
                                value: "{custom_from}",
                                oninput: move |e| {
                                    let val = e.value();
                                    custom_from.set(val.clone());
                                    apply_filter(PaycheckFilterPresetDto::Custom, val, custom_to());
                                },
                            }
                        }
                        div { class: "doodle-field",
                            label { class: "doodle-label", "To Date" }
                            input {
                                class: "doodle-input",
                                r#type: "date",
                                value: "{custom_to}",
                                oninput: move |e| {
                                    let val = e.value();
                                    custom_to.set(val.clone());
                                    apply_filter(PaycheckFilterPresetDto::Custom, custom_from(), val);
                                },
                            }
                        }
                    }
                }

                // Verified Paycheck Breakdown Card
                div { class: "doodle-card doodle-card--alt sp-stack",
                    div { class: "sp-row", style: "justify-content: space-between;",
                        div {
                            div { style: "font-weight: 900; font-size: 16px;", "Paycheck Breakdown" }
                            div { style: "font-size: 12px; font-weight: 800; color: var(--ink-muted);",
                                "{displayed_paycheck.period_label}"
                            }
                            div { style: "font-size: 12px; font-weight: 700; color: var(--ink-muted); margin-top: 2px;",
                                "{displayed_paycheck.shift_count} unpaid shifts • {displayed_paycheck.profile_name}"
                            }
                        }
                        MascotIllustration { pose: TickyPose::Calc, size: 72 }
                    }

                    div { class: "sp-stack", style: "gap: 8px; padding-top: 4px;",
                        div { class: "sp-row sp-row--between",
                            span { "Total Worked Time" }
                            strong { class: "tabular", "{format_hours_mins(displayed_paycheck.worked_seconds)}" }
                        }
                        div { class: "sp-row sp-row--between",
                            span { "Regular ({format_hours_mins(displayed_paycheck.regular_seconds)})" }
                            strong { class: "tabular", "{displayed_paycheck.formatted_regular_pay}" }
                        }
                        div { class: "sp-row sp-row--between",
                            span { "Overtime ({format_hours_mins(displayed_paycheck.overtime_seconds)})" }
                            strong { class: "tabular", "{displayed_paycheck.formatted_overtime_pay}" }
                        }
                        div { class: "sp-row sp-row--between", style: "border-top: 2.5px dashed var(--border-ink); padding-top: 10px;",
                            strong { style: "font-size: 16px;", "Total Pay" }
                            strong { class: "tabular", style: "font-size: 24px;", "{displayed_paycheck.formatted_total_pay}" }
                        }
                    }

                    if displayed_paycheck.shift_count > 0 {
                        div { class: "sp-stack", style: "gap: 8px; padding-top: 4px;",
                            DoodleButton {
                                label: "Mark as Paid".to_string(),
                                variant: ButtonVariant::Primary,
                                full_width: true,
                                icon: Some(DoodleIcon::Check),
                                onclick: move |_| {
                                    payout_note.set(String::new());
                                    show_mark_paid_sheet.set(true);
                                },
                            }
                            div { class: "sp-grid-2",
                                DoodleButton {
                                    label: "Save Excel (.xlsx)".to_string(),
                                    variant: ButtonVariant::Mint,
                                    small: true,
                                    full_width: true,
                                    icon: Some(DoodleIcon::Download),
                                    onclick: move |_| export_excel(Some(current_filter()), None, false),
                                }
                                DoodleButton {
                                    label: "Share Excel".to_string(),
                                    variant: ButtonVariant::Ghost,
                                    small: true,
                                    full_width: true,
                                    icon: Some(DoodleIcon::Share),
                                    onclick: move |_| export_excel(Some(current_filter()), None, true),
                                }
                            }
                        }
                    }
                }

                // Itemized Per-Shift Date & Time Breakdown
                div { class: "doodle-card sp-stack",
                    div { class: "sp-row sp-row--between",
                        div { style: "font-weight: 900; font-size: 16px;", "Shifts in This Paycheck" }
                        DoodleBadge {
                            label: format!("{} unpaid", displayed_paycheck.shift_count),
                            tone: "sky".to_string(),
                        }
                    }

                    if displayed_paycheck.shifts.is_empty() {
                        div { style: "text-align: center; padding: 10px 4px; color: var(--ink-muted); font-weight: 700; font-size: 13px;",
                            "No unpaid shifts in this filter. Clock in on Home or pick another date range."
                        }
                    } else {
                        div { class: "sp-slip-list",
                            div { class: "sp-slip-head",
                                span { "Date" }
                                span { style: "text-align: right;", "Hours" }
                                span { style: "text-align: right; min-width: 76px;", "Pay" }
                            }
                            for line in displayed_paycheck.shifts.iter() {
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
            } else if mode() == 1 {
                if paid_paychecks.is_empty() {
                    div { class: "doodle-card sp-stack", style: "text-align: center; padding: 24px 16px;",
                        div { style: "font-weight: 900; font-size: 16px;", "No Paid Paychecks Yet" }
                        div { style: "font-size: 13px; font-weight: 700; color: var(--ink-muted);",
                            "When you get paid, tap Mark as Paid on the Paycheck Slip tab to archive the cutoff and reset your active balance."
                        }
                    }
                } else {
                    for item in paid_paychecks.iter() {
                        {
                            let pid_save = item.id.clone();
                            let pid_share = item.id.clone();
                            let pid_expand = item.id.clone();
                            let pid_unmark = item.id.clone();
                            let pid_confirm = item.id.clone();
                            let is_expanded = expanded_paid_id().as_deref() == Some(item.id.as_str());
                            let is_confirming_unmark = confirm_unmark_id().as_deref() == Some(item.id.as_str());

                            rsx! {
                                div { class: "doodle-card sp-stack",
                                    div { class: "sp-row sp-row--between",
                                        div {
                                            div { class: "sp-row", style: "gap: 6px; flex-wrap: wrap;",
                                                strong { style: "font-size: 16px;", "{item.period_label}" }
                                                DoodleBadge { label: "Paid".to_string(), tone: "mint".to_string() }
                                            }
                                            div { style: "font-size: 12px; font-weight: 700; color: var(--ink-muted); margin-top: 2px;",
                                                "Paid {item.paid_at_label} • {item.shift_count} shifts"
                                            }
                                            if !item.note.is_empty() {
                                                div { style: "font-size: 12px; font-weight: 800; color: var(--ink); margin-top: 3px;",
                                                    "Note: {item.note}"
                                                }
                                            }
                                        }
                                        div { class: "tabular", style: "font-weight: 900; font-size: 20px;",
                                            "{item.formatted_total_pay}"
                                        }
                                    }

                                    div { class: "sp-row sp-row--between", style: "font-size: 12px; font-weight: 800; color: var(--ink-muted);",
                                        span { "Worked: {format_hours_mins(item.worked_seconds)}" }
                                        span { "OT: {format_hours_mins(item.overtime_seconds)}" }
                                    }

                                    if is_expanded {
                                        div { class: "sp-slip-list",
                                            for line in item.shifts.iter() {
                                                div { class: "sp-slip-row",
                                                    div {
                                                        div { class: "sp-slip-date", "{line.date_label}" }
                                                        div { class: "sp-slip-time", "{line.time_range_label}" }
                                                    }
                                                    div { class: "sp-slip-hrs tabular",
                                                        div { "{format_hours_mins(line.worked_seconds)}" }
                                                    }
                                                    div { class: "sp-slip-pay tabular", "{line.formatted_pay}" }
                                                }
                                            }
                                        }
                                    }

                                    div { class: "sp-grid-2",
                                        DoodleButton {
                                            label: "Save Excel".to_string(),
                                            variant: ButtonVariant::Mint,
                                            small: true,
                                            full_width: true,
                                            icon: Some(DoodleIcon::Download),
                                            onclick: move |_| export_excel(None, Some(pid_save.clone()), false),
                                        }
                                        DoodleButton {
                                            label: "Share Excel".to_string(),
                                            variant: ButtonVariant::Ghost,
                                            small: true,
                                            full_width: true,
                                            icon: Some(DoodleIcon::Share),
                                            onclick: move |_| export_excel(None, Some(pid_share.clone()), true),
                                        }
                                    }

                                    div { class: "sp-grid-2",
                                        DoodleButton {
                                            label: if is_expanded { "Hide Shifts".to_string() } else { "View Shifts".to_string() },
                                            variant: ButtonVariant::Ghost,
                                            small: true,
                                            full_width: true,
                                            onclick: move |_| {
                                                if is_expanded {
                                                    expanded_paid_id.set(None);
                                                } else {
                                                    expanded_paid_id.set(Some(pid_expand.clone()));
                                                }
                                            },
                                        }
                                        if is_confirming_unmark {
                                            DoodleButton {
                                                label: "Confirm Unmark".to_string(),
                                                variant: ButtonVariant::Coral,
                                                small: true,
                                                full_width: true,
                                                icon: Some(DoodleIcon::Refresh),
                                                onclick: move |_| {
                                                    confirm_unmark_id.set(None);
                                                    on_unmark_paid.call(pid_confirm.clone());
                                                },
                                            }
                                        } else {
                                            DoodleButton {
                                                label: "Unmark Paid".to_string(),
                                                variant: ButtonVariant::Ghost,
                                                small: true,
                                                full_width: true,
                                                onclick: move |_| confirm_unmark_id.set(Some(pid_unmark.clone())),
                                            }
                                        }
                                    }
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

            // Mark as Paid Confirmation Bottom Sheet
            if show_mark_paid_sheet() {
                div {
                    class: "sp-sheet-backdrop",
                    onclick: move |_| show_mark_paid_sheet.set(false),
                    div {
                        class: "sp-sheet sp-stack",
                        onclick: move |e| e.stop_propagation(),
                        div { class: "sp-row sp-row--between",
                            div { class: "sp-row",
                                Icon { name: DoodleIcon::Check, size: 18 }
                                h3 { style: "margin: 0; font-size: 18px; font-weight: 900;", "Mark Paycheck as Paid" }
                            }
                            DoodleButton {
                                label: String::new(),
                                variant: ButtonVariant::Ghost,
                                small: true,
                                icon: Some(DoodleIcon::Close),
                                aria_label: Some("Close".into()),
                                onclick: move |_| show_mark_paid_sheet.set(false),
                            }
                        }

                        div { class: "doodle-card doodle-card--alt sp-stack", style: "gap: 6px;",
                            div { class: "sp-row sp-row--between",
                                span { "Period" }
                                strong { "{displayed_paycheck.period_label}" }
                            }
                            div { class: "sp-row sp-row--between",
                                span { "Shifts Included" }
                                strong { "{displayed_paycheck.shift_count}" }
                            }
                            div { class: "sp-row sp-row--between",
                                span { "Total Pay" }
                                strong { class: "tabular", style: "font-size: 18px;", "{displayed_paycheck.formatted_total_pay}" }
                            }
                        }

                        div { style: "font-size: 12px; font-weight: 700; color: var(--ink-muted);",
                            "These shifts will move to Paid History and lock against edits, resetting your unpaid balance to 0."
                        }

                        div { class: "doodle-field",
                            label { class: "doodle-label", "Payroll Note (optional)" }
                            input {
                                class: "doodle-input",
                                r#type: "text",
                                placeholder: "e.g. Dec 15 Payroll",
                                value: "{payout_note}",
                                oninput: move |e| payout_note.set(e.value()),
                            }
                        }

                        div { class: "sp-grid-2",
                            DoodleButton {
                                label: "Cancel".to_string(),
                                variant: ButtonVariant::Ghost,
                                full_width: true,
                                onclick: move |_| show_mark_paid_sheet.set(false),
                            }
                            DoodleButton {
                                label: "Confirm Paid".to_string(),
                                variant: ButtonVariant::Primary,
                                full_width: true,
                                icon: Some(DoodleIcon::Check),
                                onclick: move |_| {
                                    let filter = current_filter();
                                    let note = payout_note();
                                    show_mark_paid_sheet.set(false);
                                    selected_preset.set(PaycheckFilterPresetDto::AllUnpaid);
                                    filtered_view.set(None);
                                    on_mark_paid.call((filter, note));
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}
