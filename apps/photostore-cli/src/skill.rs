use std::io::Write;

pub(super) fn run(a: &super::Args, out: &mut dyn Write, _err: &mut dyn Write) -> super::R {
    let topic = match a.positional.as_slice() {
        [] => "guide",
        [topic] => topic.as_str(),
        _ => return Err("skill accepts at most one topic".into()),
    };
    let text = photostore_automation::guide::topic(topic)
        .ok_or_else(|| format!("unknown skill topic `{topic}`; available: {}", photostore_automation::guide::TOPICS))?;
    write!(out, "{text}").map_err(|e| e.to_string())
}
