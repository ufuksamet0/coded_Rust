use coded_cli::{
    args::{self, Resume},
    commands::{self, Paint},
    headless::{self, HeadlessContext},
    routing, tui,
};
use coded_core::{
    CodedError, ErrorCode, Result,
    config::{self, ConfigEnvironment},
    modes, paths,
    session::SessionStore,
};
use std::{
    io::{self, IsTerminal, Write},
    process::ExitCode,
};
use tokio::io::AsyncReadExt;
use tokio_util::sync::CancellationToken;

#[tokio::main(worker_threads = 2)]
async fn main() -> ExitCode {
    match run().await {
        Ok(code) => ExitCode::from(code as u8),
        Err(error) => {
            let _ = writeln!(io::stderr(), "error: {}", error.message);
            ExitCode::FAILURE
        }
    }
}
async fn run() -> Result<i32> {
    let arguments = std::env::args().skip(1).collect::<Vec<_>>();
    let options = match args::parse_args(&arguments) {
        Ok(opts) => opts,
        Err(error) => {
            eprintln!("error: {error}\n\n{}", args::HELP);
            return Ok(1);
        }
    };
    if options.version {
        println!("{}", commands::VERSION);
        return Ok(0);
    }
    if options.help || options.command.as_deref() == Some("help") {
        print!("{}", args::HELP);
        return Ok(0);
    }
    let env = ConfigEnvironment::capture()?;
    let workspace = options
        .cwd
        .as_ref()
        .map(|s| paths::expand_home(s, &env.home))
        .unwrap_or_else(|| env.cwd.clone());
    let workspace = paths::normalize_workspace(&workspace, &env.cwd);
    let config = config::load(&workspace, &env, None, false)?;
    let paint = Paint(io::stdout().is_terminal() && env.get("NO_COLOR").is_none());
    let cancel = CancellationToken::new();
    let signals = signal_task(cancel.clone())?;
    let result=async {
        if options.command.as_deref()==Some("init"){return commands::init(&workspace,&paint,&mut io::stdout());}
        if options.command.as_deref()==Some("models"){return commands::models(&config,&cancel,&paint,&mut io::stdout()).await;}
        let store=SessionStore::new(workspace.clone(),&env.config_dir());
        let resume=if options.resume.is_some()||options.continue_session {
            let loaded=match &options.resume {
                Some(Resume::Id(id)) if !id.is_empty()=>store.load(id).map(Some),
                _=>store.list().and_then(|sessions|match sessions.first(){Some(meta)=>store.load(&meta.id).map(Some),None=>{eprintln!("No saved sessions for this project.");Ok(None)}}),
            };
            match loaded{Ok(data)=>data,Err(error)=>{eprintln!("! {}",error.message);None}}
        }else{None};
        let model_ref=options.model.clone().or_else(||resume.as_ref().map(|s|s.meta.model.clone())).unwrap_or_else(||config.model.clone());
        let mode_id=options.mode.clone().or_else(||resume.as_ref().map(|s|s.meta.mode.clone())).unwrap_or_else(||"build".into());
        let mode_list=modes::list_modes(&config)?;
        if !mode_list.iter().any(|m|m.id==mode_id){eprintln!("error: Unknown mode \"{mode_id}\". Available: {}",mode_list.iter().map(|m|m.id.as_str()).collect::<Vec<_>>().join(", "));return Ok(1);}
        if options.command.as_deref()==Some("doctor"){return commands::doctor(&workspace,&config,&model_ref,&env,&paint,&mut io::stdout());}
        let piped=!io::stdin().is_terminal();let interactive=!piped&&io::stdout().is_terminal();
        let mut prompt=options.prompt.clone();
        if piped {
            // Bound externally supplied stdin instead of accumulating indefinitely.
            let mut input=Vec::new();let mut stdin=tokio::io::stdin().take(32*1024*1024+1);
            tokio::select!{_=cancel.cancelled()=>return Ok(130),result=stdin.read_to_end(&mut input)=>{result.map_err(|e|CodedError::caused_by(ErrorCode::Unknown,"Could not read stdin.",e))?;}}
            if input.len()>32*1024*1024{return Err(CodedError::config("Piped input exceeds the 32 MiB safety limit."));}
            prompt=routing::join_stdin(prompt,&String::from_utf8_lossy(&input));
        }
        let context=HeadlessContext{workspace,config,model_ref,mode_id,resume};
        if routing::headless(&options,&prompt,interactive,piped){let mut opts=options.clone();opts.prompt=prompt;return headless::run_headless(&opts,context,cancel.clone(),&mut io::stdout(),&mut io::stderr()).await;}
        if !interactive {eprintln!("error: Not a terminal. Use -p \"<prompt>\" for non-interactive output.");return Ok(1);}
        tui::run(options,context,env,prompt,cancel.clone())
    }.await;
    signals.abort();
    if cancel.is_cancelled() {
        Ok(130)
    } else {
        result
    }
}
fn signal_task(cancel: CancellationToken) -> Result<tokio::task::JoinHandle<()>> {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut interrupt = signal(SignalKind::interrupt()).map_err(|e| {
            CodedError::caused_by(
                ErrorCode::Unknown,
                "Could not install interrupt handler.",
                e,
            )
        })?;
        let mut terminate = signal(SignalKind::terminate()).map_err(|e| {
            CodedError::caused_by(
                ErrorCode::Unknown,
                "Could not install termination handler.",
                e,
            )
        })?;
        Ok(tokio::spawn(async move {
            tokio::select! {_=interrupt.recv()=>{},_=terminate.recv()=>{}}
            cancel.cancel();
        }))
    }
    #[cfg(not(unix))]
    {
        Ok(tokio::spawn(async move {
            if tokio::signal::ctrl_c().await.is_ok() {
                cancel.cancel();
            }
        }))
    }
}
