//! The files the ignored tests play: the ones the environment names, else
//! the repository's own in `tests/samples` (made by `tools/make_samples.py`:
//! a minute of a test picture with Russian, Ukrainian and English sound,
//! Russian and English subtitles, chapters and a cover; a minute of MP3).

/// A video: METALMPV_SAMPLE, else `tests/samples/sample.mkv`.
pub(crate) fn video() -> String {
    named("METALMPV_SAMPLE", "sample.mkv")
}

/// An MP3 of a minute or more: METALMPV_MP3, else `tests/samples/sample.mp3`.
pub(crate) fn mp3() -> String {
    named("METALMPV_MP3", "sample.mp3")
}

fn named(var: &str, file: &str) -> String {
    std::env::var(var)
        .unwrap_or_else(|_| format!("{}/tests/samples/{file}", env!("CARGO_MANIFEST_DIR")))
}
