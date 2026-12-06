use dioxus::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickyPose {
    Splash,
    Track,
    Calc,
    Vault,
    Working,
    Break,
}

impl TickyPose {
    fn asset_path(self) -> &'static str {
        match self {
            TickyPose::Splash => "mascots/ticky_splash.svg",
            TickyPose::Track => "mascots/ticky_track.svg",
            TickyPose::Calc => "mascots/ticky_calc.svg",
            TickyPose::Vault => "mascots/ticky_vault.svg",
            TickyPose::Working => "mascots/ticky_working.svg",
            TickyPose::Break => "mascots/ticky_break.svg",
        }
    }

    fn alt_text(self) -> &'static str {
        match self {
            TickyPose::Splash => "Ticky the pocket-watch mascot waving",
            TickyPose::Track => "Ticky holding a punch card and pencil",
            TickyPose::Calc => "Ticky juggling coins and overtime badge",
            TickyPose::Vault => "Ticky hugging an offline notebook",
            TickyPose::Working => "Ticky marching on shift",
            TickyPose::Break => "Ticky relaxing on break with a mug",
        }
    }
}

#[component]
pub fn MascotIllustration(
    pose: TickyPose,
    #[props(default = 132)] size: u32,
    #[props(default = true)] animate: bool,
) -> Element {
    let class = if animate { "mascot-bob" } else { "" };
    let style = format!("width: {size}px; height: {size}px; object-fit: contain;");

    rsx! {
        div { class: "{class}",
            img {
                src: "{pose.asset_path()}",
                alt: "{pose.alt_text()}",
                style: "{style}",
            }
        }
    }
}
