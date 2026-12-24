use dioxus::prelude::*;
use shiftpay_ipc::{
    CompletedShiftDto, ManualShiftInput, ShiftCorrectionInput, WorkProfileDto,
};

use crate::bridge::format_hours_mins;
use crate::components::doodle::{ButtonVariant, DoodleBadge, DoodleButton};
use crate::components::icons::{DoodleIcon, Icon};
use crate::components::mascot::{MascotIllustration, TickyPose};

#[derive(Clone, PartialEq, Eq)]
enum ShiftFormMode {
    None,
    CreateManual,
    EditExisting(String), // shift_id
}

#[component]
pub fn ShiftsScreen(
    shifts: Vec<CompletedShiftDto>,
    profiles: Vec<WorkProfileDto>,
    active_profile_id: Option<String>,
    default_clock_in_local: String,
    default_clock_out_local: String,
    on_create_manual: EventHandler<ManualShiftInput>,
    on_correct_shift: EventHandler<ShiftCorrectionInput>,
    on_delete_shift: EventHandler<String>,
) -> Element {
    let mut selected_shift = use_signal(|| Option::<CompletedShiftDto>::None);
    let mut confirm_delete = use_signal(|| false);
    let mut expanded_months = use_signal(std::collections::HashSet::<String>::new);

    let mut form_mode = use_signal(|| ShiftFormMode::None);
    let mut form_profile_id = use_signal(|| active_profile_id.clone().unwrap_or_default());
    let mut form_in = use_signal(String::new);
    let mut form_out = use_signal(String::new);
    let mut form_unpaid_break = use_signal(|| "30".to_string());
    let mut form_paid_break = use_signal(|| "0".to_string());
    let mut form_notes = use_signal(String::new);
    let mut form_reason = use_signal(String::new);
    let mut form_error = use_signal(|| Option::<String>::None);

    let default_break_for_active = profiles
        .iter()
        .find(|p| active_profile_id.as_deref() == Some(&p.id))
        .or_else(|| profiles.first())
        .map(|p| p.default_unpaid_break_mins.to_string())
        .unwrap_or_else(|| "30".to_string());

    let open_create_form = {
        let def_in = default_clock_in_local.clone();
        let def_out = default_clock_out_local.clone();
        let def_brk = default_break_for_active.clone();
        let act_pid = active_profile_id.clone().unwrap_or_default();
        move || {
            let mut form_profile_id = form_profile_id;
            let mut form_in = form_in;
            let mut form_out = form_out;
            let mut form_unpaid_break = form_unpaid_break;
            let mut form_paid_break = form_paid_break;
            let mut form_notes = form_notes;
            let mut form_reason = form_reason;
            let mut form_error = form_error;
            let mut form_mode = form_mode;
            form_profile_id.set(act_pid.clone());
            form_in.set(def_in.clone());
            form_out.set(def_out.clone());
            form_unpaid_break.set(def_brk.clone());
            form_paid_break.set("0".to_string());
            form_notes.set(String::new());
            form_reason.set(String::new());
            form_error.set(None);
            form_mode.set(ShiftFormMode::CreateManual);
        }
    };

    let open_create_a = open_create_form.clone();
    let open_create_b = open_create_form;

    let mut open_edit_form = move |detail: CompletedShiftDto| {
        form_in.set(detail.clock_in_local_input.clone());
        form_out.set(detail.clock_out_local_input.clone());
        form_unpaid_break.set((detail.unpaid_break_seconds / 60).to_string());
        form_paid_break.set((detail.paid_break_seconds / 60).to_string());
        form_notes.set(detail.notes.clone());
        form_reason.set(detail.last_correction_reason.clone());
        form_error.set(None);
        selected_shift.set(None);
        confirm_delete.set(false);
        form_mode.set(ShiftFormMode::EditExisting(detail.id));
    };

    rsx! {
        div { class: "sp-stack sp-fade-up",
            div { class: "sp-row sp-row--between",
                div { class: "sp-row", style: "gap: 8px;",
                    h2 { style: "margin: 0; font-size: 20px; font-weight: 900;", "Shift Ledger" }
                    DoodleBadge { label: format!("{}", shifts.len()), tone: "sun".to_string() }
                }
                DoodleButton {
                    label: "Add Past Shift".to_string(),
                    variant: ButtonVariant::Mint,
                    small: true,
                    icon: Some(DoodleIcon::Plus),
                    onclick: move |_| open_create_a(),
                }
            }

            if shifts.is_empty() {
                div { class: "doodle-card doodle-card--alt sp-stack", style: "align-items: center; text-align: center;",
                    MascotIllustration { pose: TickyPose::Track, size: 120 }
                    div { style: "font-weight: 900; font-size: 17px;", "Your Notebook Is Clean!" }
                    p { style: "margin: 0; font-size: 14px; font-weight: 600; color: var(--ink-muted);",
                        "Finished shifts will show up here with your hours, breaks, and pay."
                    }
                    DoodleButton {
                        label: "Log a Past Shift".to_string(),
                        variant: ButtonVariant::Primary,
                        icon: Some(DoodleIcon::Plus),
                        onclick: move |_| open_create_b(),
                    }
                }
            } else {
                for group in group_shifts_by_month(&shifts) {
                    {
                        let month_key = group.key.clone();
                        let month_key_toggle = group.key.clone();
                        let is_open = expanded_months().contains(&month_key);
                        rsx! {
                            div { class: "sp-stack", style: "gap: 8px;",
                                div {
                                    class: "doodle-card doodle-card--clickable sp-month-header",
                                    onclick: move |_| {
                                        let mut set = expanded_months();
                                        if set.contains(&month_key_toggle) {
                                            set.remove(&month_key_toggle);
                                        } else {
                                            set.insert(month_key_toggle.clone());
                                        }
                                        expanded_months.set(set);
                                    },
                                    div {
                                        div { style: "font-weight: 900; font-size: 16px;", "{group.label}" }
                                        div { style: "font-size: 12px; font-weight: 700; color: var(--ink-muted);",
                                            "{group.shifts.len()} shift(s) • {format_hours_mins(group.total_worked_seconds)}"
                                        }
                                    }
                                    Icon {
                                        name: if is_open { DoodleIcon::ChevronDown } else { DoodleIcon::ChevronRight },
                                        size: 18,
                                    }
                                }

                                if is_open {
                                    for s in group.shifts.iter() {
                                        {
                                            let item = s.clone();
                                            rsx! {
                                                div {
                                                    class: "doodle-card doodle-card--clickable sp-stack",
                                                    onclick: move |_| {
                                                        confirm_delete.set(false);
                                                        selected_shift.set(Some(item.clone()));
                                                    },
                                                    div { class: "sp-row sp-row--between",
                                                        div {
                                                            div { style: "font-weight: 900; font-size: 16px;", "{s.profile_name}" }
                                                            div { style: "font-size: 12px; font-weight: 700; color: var(--ink-muted);",
                                                                "{s.date_label} • {s.time_range_label}"
                                                            }
                                                        }
                                                        div { style: "text-align: right;",
                                                            div { class: "tabular", style: "font-weight: 900; font-size: 18px;",
                                                                "{s.formatted_total_pay}"
                                                            }
                                                            DoodleBadge {
                                                                label: format!("@ {}", s.formatted_rate_snapshot),
                                                                tone: "ghost".to_string(),
                                                            }
                                                        }
                                                    }
                                                    div { class: "sp-row", style: "flex-wrap: wrap; gap: 6px;",
                                                        if s.is_paid {
                                                            DoodleBadge {
                                                                label: "Paid".to_string(),
                                                                tone: "mint".to_string(),
                                                            }
                                                        }
                                                        DoodleBadge {
                                                            label: format!("Worked {}", format_hours_mins(s.worked_seconds)),
                                                            tone: "mint".to_string(),
                                                        }
                                                        if s.overtime_seconds > 0 {
                                                            DoodleBadge {
                                                                label: format!("OT {}", format_hours_mins(s.overtime_seconds)),
                                                                tone: "amber".to_string(),
                                                            }
                                                        }
                                                        if s.is_overnight {
                                                            DoodleBadge {
                                                                label: "Overnight".to_string(),
                                                                tone: "sky".to_string(),
                                                            }
                                                        }
                                                        if s.entry_source == "manual" {
                                                            DoodleBadge {
                                                                label: "Manual".to_string(),
                                                                tone: "ghost".to_string(),
                                                            }
                                                        }
                                                        if s.is_corrected {
                                                            DoodleBadge {
                                                                label: "Edited".to_string(),
                                                                tone: "sun".to_string(),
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
                    }
                }
            }

            // Shift Detail Bottom Sheet
            if let Some(detail) = selected_shift() {
                div {
                    class: "sp-sheet-backdrop",
                    onclick: move |_| {
                        confirm_delete.set(false);
                        selected_shift.set(None);
                    },
                    div {
                        class: "sp-sheet sp-stack",
                        onclick: move |e| e.stop_propagation(),
                        div { class: "sp-row sp-row--between",
                            h3 { style: "margin: 0; font-size: 18px; font-weight: 900;",
                                "{detail.profile_name}"
                            }
                            DoodleBadge { label: detail.formatted_rate_snapshot.clone(), tone: "sun".to_string() }
                        }
                        div { style: "font-size: 13px; font-weight: 700; color: var(--ink-muted);",
                            "{detail.date_label} • {detail.time_range_label}"
                        }
                        div { class: "doodle-card doodle-card--alt sp-stack", style: "gap: 8px;",
                            div { class: "sp-row sp-row--between",
                                span { "Regular Pay ({format_hours_mins(detail.regular_seconds)})" }
                                strong { class: "tabular", "{detail.formatted_regular_pay}" }
                            }
                            div { class: "sp-row sp-row--between",
                                span { "Overtime Pay ({format_hours_mins(detail.overtime_seconds)})" }
                                strong { class: "tabular", "{detail.formatted_overtime_pay}" }
                            }
                            div { class: "sp-row sp-row--between", style: "border-top: 2px dashed var(--border-ink); padding-top: 8px;",
                                strong { "Total Shift Pay" }
                                strong { class: "tabular", style: "font-size: 18px;", "{detail.formatted_total_pay}" }
                            }
                        }

                        if !detail.breaks.is_empty() {
                            div { class: "sp-break-list",
                                div { style: "font-weight: 900; color: var(--ink); margin-bottom: 2px;", "Breaks Logged" }
                                for brk in detail.breaks.iter() {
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

                        if detail.is_corrected && !detail.last_correction_reason.is_empty() {
                            div { style: "font-size: 12px; font-weight: 800; color: var(--ink-muted);",
                                "Edited: {detail.last_correction_reason}"
                            }
                        }
                        if !detail.notes.is_empty() {
                            div { style: "font-size: 13px; font-weight: 700;", "Note: {detail.notes}" }
                        }

                        if detail.is_paid {
                            div { class: "sp-row", style: "padding: 10px 12px; border: 2px dashed var(--border-ink); border-radius: 14px; font-size: 12px; font-weight: 800; color: var(--ink-muted); gap: 8px;",
                                Icon { name: DoodleIcon::Lock, size: 16 }
                                span { "Locked in a Paid Paycheck — unmark in Pay Check → Paid History to edit or delete." }
                            }
                        } else {
                            {
                                let detail_for_edit = detail.clone();
                                let detail_id = detail.id.clone();
                                rsx! {
                                    div { class: "sp-grid-2",
                                        DoodleButton {
                                            label: "Edit Times".to_string(),
                                            variant: ButtonVariant::Primary,
                                            full_width: true,
                                            icon: Some(DoodleIcon::Edit),
                                            onclick: move |_| open_edit_form(detail_for_edit.clone()),
                                        }
                                        if confirm_delete() {
                                            DoodleButton {
                                                label: "Confirm Delete".to_string(),
                                                variant: ButtonVariant::Coral,
                                                full_width: true,
                                                icon: Some(DoodleIcon::Trash),
                                                onclick: move |_| {
                                                    confirm_delete.set(false);
                                                    selected_shift.set(None);
                                                    on_delete_shift.call(detail_id.clone());
                                                },
                                            }
                                        } else {
                                            DoodleButton {
                                                label: "Delete Shift".to_string(),
                                                variant: ButtonVariant::Ghost,
                                                full_width: true,
                                                icon: Some(DoodleIcon::Trash),
                                                onclick: move |_| confirm_delete.set(true),
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        DoodleButton {
                            label: "Close".to_string(),
                            variant: ButtonVariant::Ghost,
                            full_width: true,
                            onclick: move |_| {
                                confirm_delete.set(false);
                                selected_shift.set(None);
                            },
                        }
                    }
                }
            }

            // Manual Shift / Attendance Correction Sheet
            if form_mode() != ShiftFormMode::None {
                {
                    let is_edit = matches!(form_mode(), ShiftFormMode::EditExisting(_));
                    let sheet_title = if is_edit { "Edit Shift Times" } else { "Log a Past Shift" };
                    rsx! {
                        div {
                            class: "sp-sheet-backdrop",
                            onclick: move |_| form_mode.set(ShiftFormMode::None),
                            div {
                                class: "sp-sheet sp-stack",
                                onclick: move |e| e.stop_propagation(),
                                div { class: "sp-row sp-row--between",
                                    h3 { style: "margin: 0; font-size: 18px; font-weight: 900;", "{sheet_title}" }
                                    DoodleButton {
                                        label: String::new(),
                                        variant: ButtonVariant::Ghost,
                                        small: true,
                                        icon: Some(DoodleIcon::Close),
                                        aria_label: Some("Close form".into()),
                                        onclick: move |_| form_mode.set(ShiftFormMode::None),
                                    }
                                }

                                if let Some(err) = form_error() {
                                    div { class: "sp-error-banner", span { "{err}" } }
                                }

                                if !is_edit && !profiles.is_empty() {
                                    div { class: "doodle-field",
                                        label { class: "doodle-label", "Job Profile" }
                                        div { class: "sp-chips",
                                            for p in profiles.iter() {
                                                {
                                                    let pid = p.id.clone();
                                                    let selected = form_profile_id() == p.id;
                                                    rsx! {
                                                        button {
                                                            r#type: "button",
                                                            class: if selected { "sp-chip sp-chip--active" } else { "sp-chip" },
                                                            onclick: move |_| form_profile_id.set(pid.clone()),
                                                            "{p.name}"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }

                                div { class: "doodle-field",
                                    label { class: "doodle-label", "Clock In Date & Time *" }
                                    input {
                                        class: "doodle-input tabular",
                                        r#type: "datetime-local",
                                        value: "{form_in}",
                                        oninput: move |e| form_in.set(e.value()),
                                    }
                                }

                                div { class: "doodle-field",
                                    label { class: "doodle-label", "Clock Out Date & Time *" }
                                    input {
                                        class: "doodle-input tabular",
                                        r#type: "datetime-local",
                                        value: "{form_out}",
                                        oninput: move |e| form_out.set(e.value()),
                                    }
                                }

                                div { class: "sp-grid-2",
                                    div { class: "doodle-field",
                                        label { class: "doodle-label", "Unpaid Break (mins)" }
                                        input {
                                            class: "doodle-input tabular",
                                            r#type: "number",
                                            value: "{form_unpaid_break}",
                                            oninput: move |e| form_unpaid_break.set(e.value()),
                                        }
                                    }
                                    div { class: "doodle-field",
                                        label { class: "doodle-label", "Paid Break (mins)" }
                                        input {
                                            class: "doodle-input tabular",
                                            r#type: "number",
                                            value: "{form_paid_break}",
                                            oninput: move |e| form_paid_break.set(e.value()),
                                        }
                                    }
                                }

                                div { class: "doodle-field",
                                    label { class: "doodle-label", "Shift Note (optional)" }
                                    input {
                                        class: "doodle-input",
                                        placeholder: "e.g. Covered evening shift",
                                        value: "{form_notes}",
                                        oninput: move |e| form_notes.set(e.value()),
                                    }
                                }

                                div { class: "doodle-field",
                                    label { class: "doodle-label", "Why are you adding or editing this? (optional)" }
                                    input {
                                        class: "doodle-input",
                                        placeholder: "e.g. Forgot to clock out",
                                        value: "{form_reason}",
                                        oninput: move |e| form_reason.set(e.value()),
                                    }
                                }

                                DoodleButton {
                                    label: if is_edit { "Save Updated Times".to_string() } else { "Save Past Shift".to_string() },
                                    variant: ButtonVariant::Mint,
                                    full_width: true,
                                    icon: Some(DoodleIcon::Check),
                                    onclick: move |_| {
                                        if form_in().trim().is_empty() || form_out().trim().is_empty() {
                                            form_error.set(Some("Please enter both Clock In and Clock Out times.".into()));
                                            return;
                                        }
                                        let unpaid = form_unpaid_break().trim().parse::<u32>().unwrap_or(0);
                                        let paid = form_paid_break().trim().parse::<u32>().unwrap_or(0);
                                        match form_mode() {
                                            ShiftFormMode::CreateManual => {
                                                let pid = form_profile_id();
                                                on_create_manual.call(ManualShiftInput {
                                                    profile_id: if pid.is_empty() { None } else { Some(pid) },
                                                    clock_in_local: form_in(),
                                                    clock_out_local: form_out(),
                                                    unpaid_break_mins: unpaid,
                                                    paid_break_mins: paid,
                                                    notes: form_notes(),
                                                    reason: form_reason(),
                                                });
                                                form_mode.set(ShiftFormMode::None);
                                            }
                                            ShiftFormMode::EditExisting(shift_id) => {
                                                on_correct_shift.call(ShiftCorrectionInput {
                                                    shift_id,
                                                    clock_in_local: form_in(),
                                                    clock_out_local: form_out(),
                                                    unpaid_break_mins: unpaid,
                                                    paid_break_mins: paid,
                                                    notes: form_notes(),
                                                    reason: form_reason(),
                                                });
                                                form_mode.set(ShiftFormMode::None);
                                            }
                                            ShiftFormMode::None => {}
                                        }
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

struct MonthShiftGroup {
    key: String,
    label: String,
    total_worked_seconds: i64,
    shifts: Vec<CompletedShiftDto>,
}

fn month_year_label(clock_in_local_input: &str) -> (String, String) {
    let ym = clock_in_local_input.get(..7).unwrap_or("unknown");
    let mut parts = ym.split('-');
    let year = parts.next().unwrap_or("");
    let month_name = match parts.next().unwrap_or("") {
        "01" => "January",
        "02" => "February",
        "03" => "March",
        "04" => "April",
        "05" => "May",
        "06" => "June",
        "07" => "July",
        "08" => "August",
        "09" => "September",
        "10" => "October",
        "11" => "November",
        "12" => "December",
        _ => return (ym.to_string(), ym.to_string()),
    };
    (ym.to_string(), format!("{month_name} {year}"))
}

fn group_shifts_by_month(shifts: &[CompletedShiftDto]) -> Vec<MonthShiftGroup> {
    let mut groups: Vec<MonthShiftGroup> = Vec::new();
    for s in shifts {
        let (key, label) = month_year_label(&s.clock_in_local_input);
        if let Some(existing) = groups.iter_mut().find(|g| g.key == key) {
            existing.total_worked_seconds += s.worked_seconds;
            existing.shifts.push(s.clone());
        } else {
            groups.push(MonthShiftGroup {
                key,
                label,
                total_worked_seconds: s.worked_seconds,
                shifts: vec![s.clone()],
            });
        }
    }
    groups
}
