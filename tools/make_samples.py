"""Generate the sample files the ignored tests play (tests/samples).

    python tools/make_samples.py

Needs ffmpeg (with libx264, libopus, libmp3lame) on PATH. The files are
committed; run this again only to change them.

sample.mkv: 60 s, 320x240 at 25 fps (H.264, a keyframe a second; SMPTE bars
with a moving test picture in the middle third), three
stereo Opus sound tracks (Russian, Ukrainian, English; the Russian one the
default, so a language preference has to choose), Russian and English SRT
subtitles, three chapters, a cover attached (cover.jpg).
sample.mp3: 60 s of a tone, 32 kb/s, with ID3 tags.
Kept small (about 1 MB both): the picture and the sound only have to be there.
"""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "tests" / "samples"
DURATION = 60

# Without encoder versions and dates, so the files change only when this does.
BITEXACT = ["-fflags", "+bitexact", "-flags:v", "+bitexact", "-flags:a", "+bitexact"]


def srt(lines: list[tuple[float, float, str]]) -> str:
    def stamp(t: float) -> str:
        ms = round(t * 1000)
        return f"{ms // 3600000:02}:{ms // 60000 % 60:02}:{ms // 1000 % 60:02},{ms % 1000:03}"

    return "".join(
        f"{i}\n{stamp(a)} --> {stamp(b)}\n{text}\n\n" for i, (a, b, text) in enumerate(lines, 1)
    )


def run(args: list[str]) -> None:
    print(" ".join(args))
    subprocess.run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", *args], check=True)


def main() -> int:
    if shutil.which("ffmpeg") is None:
        print("ffmpeg is not on PATH", file=sys.stderr)
        return 1
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        starts = range(1, DURATION, 4)
        (tmp / "rus.srt").write_text(
            srt([(s, s + 2, f"Строка {n}") for n, s in enumerate(starts, 1)]), encoding="utf-8"
        )
        (tmp / "eng.srt").write_text(
            srt([(s, s + 2, f"Line {n}") for n, s in enumerate(starts, 1)]), encoding="utf-8"
        )
        chapters = [(0, 20, "Opening"), (20, 40, "Middle"), (40, DURATION, "End")]
        (tmp / "chapters.txt").write_text(
            ";FFMETADATA1\ntitle=MetalMPV sample\n"
            + "".join(
                f"[CHAPTER]\nTIMEBASE=1/1000\nSTART={a * 1000}\nEND={b * 1000}\ntitle={t}\n"
                for a, b, t in chapters
            ),
            encoding="utf-8",
        )
        cover = tmp / "cover.jpg"
        run(["-f", "lavfi", "-i", "testsrc2=size=300x300", "-frames:v", "1", "-q:v", "5",
             *BITEXACT, str(cover)])

        tones = [("rus", "Русский", 330), ("ukr", "Українська", 440), ("eng", "English", 550)]
        # Still bars at the top and the bottom (subtitles burnt in show
        # there, `clip_of_sample`), a moving test picture in the middle.
        picture = (
            f"smptebars=size=320x240:rate=25:duration={DURATION}[bg];"
            f"testsrc2=size=160x100:rate=25:duration={DURATION}[fg];"
            "[bg][fg]overlay=80:70[out0]"
        )
        args = ["-f", "lavfi", "-i", picture]
        for _, _, hz in tones:
            args += ["-f", "lavfi", "-i",
                     f"sine=frequency={hz}:duration={DURATION},aformat=channel_layouts=stereo"]
        subs = [("rus", "Русские", tmp / "rus.srt"), ("eng", "English", tmp / "eng.srt")]
        for _, _, path in subs:
            args += ["-i", str(path)]
        meta = 1 + len(tones) + len(subs)
        args += ["-i", str(tmp / "chapters.txt")]
        args += ["-map", "0:v"]
        args += [x for i in range(len(tones)) for x in ("-map", f"{1 + i}:a")]
        args += [x for i in range(len(subs)) for x in ("-map", f"{1 + len(tones) + i}:s")]
        args += ["-map_metadata", str(meta), "-map_chapters", str(meta)]
        args += ["-c:v", "libx264", "-preset", "veryslow", "-crf", "40", "-g", "25",
                 "-pix_fmt", "yuv420p", "-c:a", "libopus", "-b:a", "12k", "-c:s", "srt"]
        for i, (lang, title, _) in enumerate(tones):
            args += [f"-metadata:s:a:{i}", f"language={lang}", f"-metadata:s:a:{i}", f"title={title}",
                     f"-disposition:a:{i}", "default" if i == 0 else "0"]
        for i, (lang, title, _) in enumerate(subs):
            args += [f"-metadata:s:s:{i}", f"language={lang}", f"-metadata:s:s:{i}", f"title={title}",
                     f"-disposition:s:{i}", "0"]
        args += ["-attach", str(cover), "-metadata:s:t", "mimetype=image/jpeg",
                 "-metadata:s:t", "filename=cover.jpg"]
        run([*args, *BITEXACT, str(OUT / "sample.mkv")])

        run(["-f", "lavfi", "-i", f"sine=frequency=440:duration={DURATION}",
             "-c:a", "libmp3lame", "-b:a", "32k", "-ac", "1",
             "-metadata", "title=Tone", "-metadata", "artist=MetalMPV", "-metadata", "album=Samples",
             "-id3v2_version", "3", *BITEXACT, str(OUT / "sample.mp3")])
    for f in sorted(OUT.iterdir()):
        print(f"{f.relative_to(ROOT)}: {f.stat().st_size // 1024} KB")
    return 0


if __name__ == "__main__":
    sys.exit(main())
