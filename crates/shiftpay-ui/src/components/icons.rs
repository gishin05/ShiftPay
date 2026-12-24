use dioxus::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoodleIcon {
    BrandWatch,
    Clock,
    Ledger,
    Calculator,
    Settings,
    Briefcase,
    Sun,
    Moon,
    Smartphone,
    Coffee,
    TeaLeaf,
    Play,
    Stop,
    ArrowRight,
    ArrowLeft,
    Plus,
    Close,
    Edit,
    Trash,
    Check,
    Info,
    Refresh,
    Download,
    Sparkles,
    Code,
    ExternalLink,
    Share,
    Calendar,
    Lock,
    MoreVertical,
    ChevronDown,
    ChevronRight,
}

#[component]
pub fn Icon(name: DoodleIcon, #[props(default = 18)] size: u32) -> Element {
    let sz = format!("{size}px");
    let style = format!("width: {sz}; height: {sz}; flex-shrink: 0; display: block;");

    match name {
        DoodleIcon::BrandWatch => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                rect { x: "9", y: "2", width: "6", height: "3", rx: "1" }
                circle { cx: "12", cy: "14", r: "8" }
                path { d: "M12 10v4l2.5 1.5" }
            }
        },
        DoodleIcon::Clock => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                circle { cx: "12", cy: "12", r: "9" }
                path { d: "M12 7v5l3 2" }
            }
        },
        DoodleIcon::Ledger => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                rect { x: "5", y: "3", width: "15", height: "18", rx: "2.5" }
                path { d: "M3 8h3M3 12h3M3 16h3" }
                path { d: "M10 8h6M10 12h6M10 16h4" }
            }
        },
        DoodleIcon::Calculator => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                rect { x: "4", y: "3", width: "16", height: "18", rx: "3" }
                rect { x: "7.5", y: "6.5", width: "9", height: "3.5", rx: "1" }
                circle { cx: "8.5", cy: "13.5", r: "1", fill: "currentColor" }
                circle { cx: "12", cy: "13.5", r: "1", fill: "currentColor" }
                circle { cx: "15.5", cy: "13.5", r: "1", fill: "currentColor" }
                circle { cx: "8.5", cy: "17", r: "1", fill: "currentColor" }
                circle { cx: "12", cy: "17", r: "1", fill: "currentColor" }
                circle { cx: "15.5", cy: "17", r: "1", fill: "currentColor" }
            }
        },
        DoodleIcon::Settings => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M4 7h10M18 7h2" }
                circle { cx: "16", cy: "7", r: "2" }
                path { d: "M4 12h4M12 12h8" }
                circle { cx: "10", cy: "12", r: "2" }
                path { d: "M4 17h10M18 17h2" }
                circle { cx: "16", cy: "17", r: "2" }
            }
        },
        DoodleIcon::Briefcase => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                rect { x: "3", y: "7", width: "18", height: "13", rx: "2.5" }
                path { d: "M8 7V5a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" }
                path { d: "M3 13h18" }
            }
        },
        DoodleIcon::Sun => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                circle { cx: "12", cy: "12", r: "4" }
                path { d: "M12 2v2.5M12 19.5V22M4.93 4.93l1.77 1.77M17.3 17.3l1.77 1.77M2 12h2.5M19.5 12H22M4.93 19.07l1.77-1.77M17.3 6.7l1.77-1.77" }
            }
        },
        DoodleIcon::Moon => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M20.5 14.5A8.5 8.5 0 0 1 9.5 3.5a8.5 8.5 0 1 0 11 11z" }
            }
        },
        DoodleIcon::Smartphone => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                rect { x: "6", y: "2.5", width: "12", height: "19", rx: "2.5" }
                path { d: "M11 18h2" }
            }
        },
        DoodleIcon::Coffee => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M4 10h12v5a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5v-5z" }
                path { d: "M16 11h2a2.5 2.5 0 0 1 0 5h-2" }
                path { d: "M8 4.5c0 1 .8 1.5.8 2.5M12 4.5c0 1 .8 1.5.8 2.5" }
            }
        },
        DoodleIcon::TeaLeaf => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M4 10h12v5a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5v-5z" }
                path { d: "M16 11h2a2.5 2.5 0 0 1 0 5h-2" }
                path { d: "M8 14.5l2 2 3.5-3.5" }
            }
        },
        DoodleIcon::Play => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "currentColor",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linejoin: "round",
                style: "{style}",
                polygon { points: "7,5 19,12 7,19" }
            }
        },
        DoodleIcon::Stop => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "currentColor",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linejoin: "round",
                style: "{style}",
                rect { x: "6", y: "6", width: "12", height: "12", rx: "2.5" }
            }
        },
        DoodleIcon::ArrowRight => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M5 12h14M13 6l6 6-6 6" }
            }
        },
        DoodleIcon::ArrowLeft => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M19 12H5M11 18l-6-6 6-6" }
            }
        },
        DoodleIcon::Plus => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.4",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M12 5v14M5 12h14" }
            }
        },
        DoodleIcon::Close => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.4",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M18 6L6 18M6 6l12 12" }
            }
        },
        DoodleIcon::Edit => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M12 20h9" }
                path { d: "M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z" }
            }
        },
        DoodleIcon::Trash => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M3 6h18" }
                path { d: "M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" }
                path { d: "M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6" }
            }
        },
        DoodleIcon::Check => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.5",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M20 6L9 17l-5-5" }
            }
        },
        DoodleIcon::Info => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                circle { cx: "12", cy: "12", r: "9" }
                path { d: "M12 11v5" }
                circle { cx: "12", cy: "8", r: "0.7", fill: "currentColor" }
            }
        },
        DoodleIcon::Refresh => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M21 12a9 9 0 1 1-2.64-6.36" }
                path { d: "M21 4v5h-5" }
            }
        },
        DoodleIcon::Download => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M12 4v11M7 10l5 5 5-5" }
                path { d: "M5 19h14" }
            }
        },
        DoodleIcon::Sparkles => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M12 3l1.8 4.2L18 9l-4.2 1.8L12 15l-1.8-4.2L6 9l4.2-1.8L12 3z" }
                path { d: "M19 15l.9 2.1L22 18l-2.1.9L19 21l-.9-2.1L16 18l2.1-.9L19 15z" }
            }
        },
        DoodleIcon::Code => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M8 8l-4 4 4 4M16 8l4 4-4 4M13.5 6l-3 12" }
            }
        },
        DoodleIcon::ExternalLink => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M14 4h6v6M10 14L20 4" }
                path { d: "M18 13v6a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" }
            }
        },
        DoodleIcon::Share => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                circle { cx: "18", cy: "5", r: "3" }
                circle { cx: "6", cy: "12", r: "3" }
                circle { cx: "18", cy: "19", r: "3" }
                path { d: "M8.6 13.5l6.8 4M15.4 6.5l-6.8 4" }
            }
        },
        DoodleIcon::Calendar => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                rect { x: "3", y: "4", width: "18", height: "18", rx: "2.5" }
                path { d: "M16 2v4M8 2v4M3 10h18" }
            }
        },
        DoodleIcon::Lock => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                rect { x: "4", y: "11", width: "16", height: "10", rx: "2.5" }
                path { d: "M8 11V7a4 4 0 0 1 8 0v4" }
            }
        },
        DoodleIcon::MoreVertical => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "currentColor",
                stroke: "none",
                style: "{style}",
                circle { cx: "12", cy: "5", r: "2" }
                circle { cx: "12", cy: "12", r: "2" }
                circle { cx: "12", cy: "19", r: "2" }
            }
        },
        DoodleIcon::ChevronDown => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.4",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M6 9l6 6 6-6" }
            }
        },
        DoodleIcon::ChevronRight => rsx! {
            svg {
                view_box: "0 0 24 24",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2.4",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                style: "{style}",
                path { d: "M9 6l6 6-6 6" }
            }
        },
    }
}
