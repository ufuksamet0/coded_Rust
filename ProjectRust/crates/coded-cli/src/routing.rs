use crate::args::CliOptions;
/// Original routing: stdin is trimmed and appended with one blank line.
/// A positional prompt only starts headless when either stream is not a TTY.
pub fn join_stdin(prompt: Option<String>, input: &str) -> Option<String> {
    let input = input.trim();
    if input.is_empty() {
        return prompt;
    }
    Some(match prompt {
        Some(prompt) if !prompt.is_empty() && prompt != "-" => format!("{prompt}\n\n{input}"),
        _ => input.into(),
    })
}
pub fn headless(
    options: &CliOptions,
    prompt: &Option<String>,
    interactive: bool,
    piped: bool,
) -> bool {
    let has_prompt = prompt.as_ref().is_some_and(|s| !s.is_empty());
    (has_prompt || options.json)
        && (options.json
            || options.explicit_print
            || (piped && *prompt != options.prompt)
            || !interactive)
}
