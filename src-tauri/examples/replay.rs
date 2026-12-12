//! Replays WAV recordings through a model with the app's default decode settings.
//!
//! cargo run --release --example replay -- --model <file.gguf> [--language pl] [--greedy] [--cpu] [--perf] <file.wav>...
//!
//! `--greedy` turns off Whisper's temperature fallback, to compare; `--perf` prints the engine's step counts.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use transcribe_cpp::{
    Backend, BackendMask, Model, ModelOptions, RunExtension, RunOptions, WhisperRunOptions,
};

struct Args {
    model: PathBuf,
    language: Option<String>,
    greedy: bool,
    cpu: bool,
    perf: bool,
    files: Vec<PathBuf>,
}

fn parse_args() -> Result<Args, String> {
    let mut model = None;
    let mut language = None;
    let (mut greedy, mut cpu, mut perf) = (false, false, false);
    let mut files = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--model" => model = args.next().map(PathBuf::from),
            "--language" => language = args.next(),
            "--greedy" => greedy = true,
            "--cpu" => cpu = true,
            "--perf" => perf = true,
            flag if flag.starts_with("--") => return Err(format!("unknown flag {flag}")),
            file => files.push(PathBuf::from(file)),
        }
    }
    let model = model.ok_or("--model is required")?;
    if files.is_empty() {
        return Err("no WAV files given".into());
    }
    Ok(Args {
        model,
        language,
        greedy,
        cpu,
        perf,
        files,
    })
}

fn load_wav(path: &PathBuf) -> Result<Vec<f32>, String> {
    let mut reader = hound::WavReader::open(path).map_err(|e| e.to_string())?;
    let spec = reader.spec();
    if spec.sample_rate != 16_000 || spec.channels != 1 {
        return Err(format!(
            "needs 16 kHz mono, got {} Hz x{}",
            spec.sample_rate, spec.channels
        ));
    }
    let samples: Result<Vec<f32>, hound::Error> = match spec.sample_format {
        hound::SampleFormat::Int => reader
            .samples::<i16>()
            .map(|s| s.map(|s| s as f32 / 32768.0))
            .collect(),
        hound::SampleFormat::Float => reader.samples::<f32>().collect(),
    };
    samples.map_err(|e| e.to_string())
}

struct StderrLog;

impl log::Log for StderrLog {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.target() == "transcribe_cpp"
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            eprintln!("  {}", record.args());
        }
    }

    fn flush(&self) {}
}

fn run(args: Args) -> Result<(), String> {
    if args.perf {
        std::env::set_var("TRANSCRIBE_PERF_DEBUG", "1");
        log::set_logger(&StderrLog).map_err(|e| e.to_string())?;
        log::set_max_level(log::LevelFilter::Debug);
        transcribe_cpp::init_logging();
    } else {
        transcribe_cpp::disable_logging();
    }
    let mask = if args.cpu {
        BackendMask::CPU
    } else {
        BackendMask::ALL
    };
    transcribe_cpp::init_backends_with(None::<&std::path::Path>, mask)
        .map_err(|e| format!("backends: {e}"))?;

    let options = ModelOptions {
        backend: if args.cpu {
            Backend::Cpu
        } else {
            Backend::Auto
        },
        ..Default::default()
    };
    let model = Model::load_with(&args.model, &options).map_err(|e| format!("load: {e}"))?;
    let device = model.device().map(|d| d.name).unwrap_or_default();
    println!("{} on {} ({device})", model.arch(), model.backend());

    let run_options = RunOptions {
        language: args.language.clone(),
        family: (args.greedy && model.arch() == "whisper").then(|| {
            RunExtension::Whisper(WhisperRunOptions {
                temperature_inc: Some(0.0),
                ..Default::default()
            })
        }),
        ..Default::default()
    };
    let mut session = model.session().map_err(|e| format!("session: {e}"))?;
    for file in &args.files {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        let pcm = match load_wav(file) {
            Ok(pcm) => pcm,
            Err(e) => {
                println!("{name}: {e}");
                continue;
            }
        };
        let audio_s = pcm.len() as f32 / 16_000.0;
        let started = Instant::now();
        let result = session.run(&pcm, &run_options);
        let took = started.elapsed().as_secs_f32();
        match result {
            Ok(t) => println!(
                "{name}: {audio_s:.2} s audio in {took:.2} s (encode {:.0} ms, decode {:.0} ms, {} tokens): {}",
                t.timings.encode_ms,
                t.timings.decode_ms,
                t.tokens.len(),
                t.text.trim()
            ),
            Err(e) => println!("{name}: failed after {took:.2} s: {e}"),
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match parse_args().and_then(run) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("replay: {e}");
            ExitCode::FAILURE
        }
    }
}
