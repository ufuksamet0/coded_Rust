use serde::{Deserialize, Serialize};

pub const HELP: &str = include_str!("../../../assets/cli-help.txt");
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Resume {
    Id(String),
    Latest(bool),
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    pub explicit_print: bool,
    pub json: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    pub yolo: bool,
    pub yes: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resume: Option<Resume>,
    pub continue_session: bool,
    pub help: bool,
    pub version: bool,
}

pub fn parse_args(args: &[String]) -> std::result::Result<CliOptions, String> {
    let mut options = CliOptions::default();
    let mut i = 0;
    let mut positional = Vec::new();
    if let Some(command) = args
        .first()
        .filter(|s| ["init", "doctor", "models", "help"].contains(&s.as_str()))
    {
        options.command = Some(command.clone());
        i = 1;
    }
    while i < args.len() {
        let arg = &args[i];
        let next = |i: &mut usize| -> std::result::Result<String, String> {
            let value = args
                .get(*i + 1)
                .ok_or_else(|| format!("Missing value for {arg}"))?;
            *i += 1;
            Ok(value.clone())
        };
        match arg.as_str() {
            "--help" | "-h" => options.help = true,
            "--version" | "-v" => options.version = true,
            "--json" => options.json = true,
            "--yolo" | "--dangerously-skip-permissions" => options.yolo = true,
            "--yes" | "-y" => options.yes = true,
            "--continue" | "-c" => options.continue_session = true,
            "--print" | "-p" => {
                options.prompt = Some(next(&mut i)?);
                options.explicit_print = true;
            }
            "--mode" => options.mode = Some(next(&mut i)?),
            "--model" | "-m" => options.model = Some(next(&mut i)?),
            "--cwd" => options.cwd = Some(next(&mut i)?),
            "--resume" => {
                if let Some(value) = args
                    .get(i + 1)
                    .filter(|s| !s.is_empty() && !s.starts_with('-'))
                {
                    options.resume = Some(Resume::Id(value.clone()));
                    i += 1;
                } else {
                    options.resume = Some(Resume::Latest(true));
                }
            }
            other if other.starts_with("--print=") => {
                options.prompt = Some(other[8..].into());
                options.explicit_print = true;
            }
            other if other.starts_with("--mode=") => options.mode = Some(other[7..].into()),
            other if other.starts_with("--model=") => options.model = Some(other[8..].into()),
            other if other.starts_with("--cwd=") => options.cwd = Some(other[6..].into()),
            other if other.starts_with("--resume=") => {
                options.resume = Some(Resume::Id(other[9..].into()))
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("Unknown option: {other}"));
            }
            _ => positional.push(arg.clone()),
        }
        i += 1;
    }
    if options.prompt.as_ref().is_none_or(|s| s.is_empty()) && !positional.is_empty() {
        options.prompt = Some(positional.join(" "));
    }
    Ok(options)
}
