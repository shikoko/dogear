//! How long each picture of a film shows, so that the notebook can go through it one at a time. A browser doesn't say.
//! If the file doesn't either, the notebook finds it out while the film plays.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::after::{Kind, about_the_video};

/// What a WebM says about its video is at the start.
const START: u64 = 1 << 20;
/// Anything else isn't the time of one picture.
const LIKELY: std::ops::RangeInclusive<f64> = 0.002..=1.0;

/// In seconds. 0 if the file doesn't say.
pub fn of(path: &Path, kind: Kind) -> f64 {
    let said = File::open(path).ok().and_then(|mut file| match kind {
        Kind::Mp4 => in_mp4(&about_the_video(&mut file).ok()??),
        Kind::WebM => {
            let mut start = Vec::new();
            file.take(START).read_to_end(&mut start).ok()?;
            in_webm(&start)
        }
        Kind::Picture(_) => None,
    });
    said.filter(|seconds| LIKELY.contains(seconds)).unwrap_or(0.0)
}

fn number(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// The parts that are in a part of an MP4, with their names.
fn parts(mut inside: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    std::iter::from_fn(move || {
        let size = number(inside, 0)? as usize;
        let part = (inside.get(4..8)?, inside.get(8..size)?);
        inside = &inside[size..];
        Some(part)
    })
}

fn part<'a>(inside: &'a [u8], name: &[u8]) -> Option<&'a [u8]> {
    parts(inside).find(|(its, _)| *its == name).map(|(_, inside)| inside)
}

/// The time that most of its pictures show.
fn in_mp4(about: &[u8]) -> Option<f64> {
    let video = parts(about).filter(|(name, _)| *name == b"trak").find_map(|(_, track)| {
        let media = part(track, b"mdia")?;
        (part(media, b"hdlr")?.get(8..12)? == b"vide").then_some(media)
    })?;
    let head = part(video, b"mdhd")?;
    // The newer kind has longer dates before it.
    let in_a_second = number(head, if head.first() == Some(&1) { 20 } else { 12 })?;
    let times = part(part(part(video, b"minf")?, b"stbl")?, b"stts")?;
    let kinds = times.get(8..)?.as_chunks::<8>().0.iter().filter_map(|kind| Some((number(kind, 0)?, number(kind, 4)?)));
    let (_, each) = kinds.max_by_key(|(count, _)| *count)?;
    (in_a_second > 0).then(|| f64::from(each) / f64::from(in_a_second))
}

const SEGMENT: u64 = 0x1853_8067;
const TRACKS: u64 = 0x1654_ae6b;
const TRACK: u64 = 0xae;
const TYPE: u64 = 0x83;
const EACH: u64 = 0x23_e383;

/// A number whose first bits say how long it is. In a name they're part of it.
fn short_number(bytes: &[u8], is_name: bool) -> Option<(u64, usize)> {
    let first = *bytes.first()?;
    let length = first.leading_zeros() as usize + 1;
    let start = if is_name { u64::from(first) } else { u64::from(first) & ((1 << (8 - length.min(8))) - 1) };
    let rest = bytes.get(1..length).filter(|_| length <= 8)?;
    Some((rest.iter().fold(start, |number, byte| number << 8 | u64::from(*byte)), length))
}

/// The same for a WebM. Only the start is there, so the last one can be longer than what's left.
fn elements(mut inside: &[u8]) -> impl Iterator<Item = (u64, &[u8])> {
    std::iter::from_fn(move || {
        let (name, after_name) = short_number(inside, true)?;
        let (size, after_size) = short_number(&inside[after_name..], false)?;
        let rest = &inside[after_name + after_size..];
        let (its, others) = rest.split_at(usize::try_from(size).unwrap_or(usize::MAX).min(rest.len()));
        inside = others;
        Some((name, its))
    })
}

fn element(inside: &[u8], name: u64) -> Option<&[u8]> {
    elements(inside).find(|(its, _)| *its == name).map(|(_, inside)| inside)
}

fn in_webm(start: &[u8]) -> Option<f64> {
    let tracks = element(element(start, SEGMENT)?, TRACKS)?;
    let videos = elements(tracks).filter(|(name, its)| *name == TRACK && element(its, TYPE) == Some(&[1]));
    let each = videos.map(|(_, its)| its).find_map(|its| element(its, EACH))?;
    let billionths = each.iter().take(8).fold(0_u64, |number, byte| number << 8 | u64::from(*byte));
    Some(billionths as f64 / 1e9)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn part(name: &[u8], inside: &[u8]) -> Vec<u8> {
        [&(inside.len() as u32 + 8).to_be_bytes()[..], name, inside].concat()
    }

    /// What an MP4 says about a track: how many of its parts are how long.
    fn track(kind: &[u8], in_a_second: u32, times: &[(u32, u32)]) -> Vec<u8> {
        let numbers = |all: &[u32]| all.iter().flat_map(|number| number.to_be_bytes()).collect::<Vec<_>>();
        let times: Vec<_> = times.iter().flat_map(|(count, each)| [*count, *each]).collect();
        let times = part(b"stts", &[numbers(&[0, times.len() as u32 / 2]), numbers(&times)].concat());
        let media = [
            part(b"mdhd", &numbers(&[0, 1, 2, in_a_second, 900])),
            part(b"hdlr", &[&[0; 8], kind, &[0; 12]].concat()),
            part(b"minf", &[part(b"vmhd", &[0; 12]), part(b"stbl", &times)].concat()),
        ];
        part(b"trak", &[part(b"tkhd", &[0; 84]), part(b"mdia", &media.concat())].concat())
    }

    /// An MP4 with 24 pictures a second, and something after what's looked at that makes each one another.
    pub fn film(more: &str) -> Vec<u8> {
        let codec = part(b"free", &[&b"avc1......avcC"[..], &[1, 100, 0, 40]].concat());
        let about = [part(b"mvhd", &[0; 100]), track(b"soun", 48_000, &[(9, 1024)]), video(), codec].concat();
        [part(b"ftyp", b"isomavc1"), part(b"moov", &about), part(b"mdat", more.as_bytes())].concat()
    }

    fn video() -> Vec<u8> {
        track(b"vide", 12_288, &[(1, 1024), (70, 512), (1, 600)])
    }

    #[test]
    fn an_mp4_says_how_long_each_picture_shows() {
        assert_eq!(in_mp4(&video()), Some(1.0 / 24.0));
        assert_eq!(in_mp4(&track(b"soun", 48_000, &[(9, 1024)])), None);
        let whole = video();
        for length in 0..whole.len() {
            // Cut off anywhere, it isn't known.
            assert_eq!(in_mp4(&whole[..length]), None);
        }
    }

    #[test]
    fn a_webm_says_it_too() {
        let billionths = [0x23, 0xe3, 0x83, 0x84, 0x02, 0x7b, 0xc8, 0x6b];
        let sound = [0xae, 0x87, 0x83, 0x81, 2, 0x23, 0xe3, 0x83, 0x80];
        let video = [&[0xae, 0x8b, 0x83, 0x81, 1][..], &billionths].concat();
        let tracks = [&[0x16, 0x54, 0xae, 0x6b, 0x80 + 9 + 13][..], &sound, &video].concat();
        // One that was made while it was shown doesn't say how long it is.
        let long = [0x01, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff];
        let start = [&[0x1a, 0x45, 0xdf, 0xa3, 0x81, 0][..], &[0x18, 0x53, 0x80, 0x67], &long, &tracks].concat();
        assert!((in_webm(&start).unwrap() - 1.0 / 24.0).abs() < 1e-6, "{:?}", in_webm(&start));
        assert_eq!(in_webm(&start[..20]), None);
        assert_eq!(in_webm(b""), None);
    }
}
