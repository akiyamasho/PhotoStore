//! Embedded agent documentation shared by the CLI and MCP server.
pub const TOPICS: &str = "guide, context, plans, drawing, pixel, sakuga (animation), video, timelapse";

pub fn topic(name: &str) -> Option<&'static str> {
    match name {
        "guide" => Some(include_str!("../../../docs/agents/guide.md")),
        "context" => Some(include_str!("../../../docs/agents/context.md")),
        "plans" => Some(include_str!("../../../docs/agents/plans.md")),
        "drawing" => Some(include_str!("../../../docs/agents/drawing.md")),
        "pixel" => Some(include_str!("../../../docs/agents/pixel.md")),
        "sakuga" | "animation" => Some(include_str!("../../../docs/agents/sakuga.md")),
        "video" => Some(include_str!("../../../docs/agents/video.md")),
        "timelapse" => Some(include_str!("../../../docs/agents/timelapse.md")),
        _ => None,
    }
}
