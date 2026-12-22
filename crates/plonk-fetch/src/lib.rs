use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

use sha2::{Digest, Sha256};
use thiserror::Error;
use ureq::Agent;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);
const TEXT_TIMEOUT: Duration = Duration::from_secs(60);
const BLOCK: usize = 64 * 1024;
const CLIENT: &str = "plonk";

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum FetchError {
    #[error("the download of {0} failed")]
    Download(String, #[source] Box<ureq::Error>),
    #[error("{} could not be written", .0.display())]
    Save(PathBuf, #[source] std::io::Error),
    #[error("{0} does not match its published sha-256; nothing was kept")]
    Checksum(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source<'a> {
    pub url: &'a str,
    pub sums: Option<&'a str>,
}

impl<'a> Source<'a> {
    fn name(self) -> &'a str {
        self.url.rsplit('/').next().unwrap_or(self.url)
    }
}

fn agent(whole: Option<Duration>) -> Agent {
    Agent::config_builder()
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_recv_response(Some(ANSWER_TIMEOUT))
        .timeout_global(whole)
        .user_agent(CLIENT)
        .build()
        .into()
}

fn failed(url: &str) -> impl Fn(ureq::Error) -> FetchError {
    move |error| FetchError::Download(url.into(), error.into())
}

pub fn text(url: &str) -> Result<String, FetchError> {
    agent(Some(TEXT_TIMEOUT))
        .get(url)
        .call()
        .and_then(|mut response| response.body_mut().read_to_string())
        .map_err(failed(url))
}

fn listed(sums: &str, file: &str, digest: &[u8]) -> bool {
    sums.lines()
        .find_map(|line| line.strip_suffix(file))
        .map(str::trim)
        .is_some_and(|hex| {
            hex.len() == digest.len() * 2
                && hex.as_bytes().chunks(2).zip(digest).all(|(pair, byte)| {
                    str::from_utf8(pair).is_ok_and(|pair| u8::from_str_radix(pair, 16) == Ok(*byte))
                })
        })
}

fn copy(
    mut from: impl Read,
    mut to: impl Write,
    total: Option<u64>,
    progress: &mut dyn FnMut(u8),
) -> std::io::Result<[u8; 32]> {
    let (mut hash, mut block) = (Sha256::new(), vec![0; BLOCK]);
    let (mut done, mut shown) = (0_u64, 0_u8);
    loop {
        let read = from.read(&mut block)?;
        if read == 0 {
            return Ok(hash.finalize().into());
        }
        to.write_all(&block[..read])?;
        hash.update(&block[..read]);
        done += read as u64;
        let percent = total.map_or(0, |total| (done * 100 / total.max(1)).min(100) as u8);
        if percent > shown {
            shown = percent;
            progress(percent);
        }
    }
}

pub fn fetch(
    source: Source<'_>,
    to: &Path,
    progress: &mut dyn FnMut(u8),
) -> Result<(), FetchError> {
    let save = |error| FetchError::Save(to.into(), error);
    let part = to.with_extension("part");
    to.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .map_err(save)?;
    let mut response = agent(None)
        .get(source.url)
        .call()
        .map_err(failed(source.url))?;
    let total = response.body().content_length();
    let digest = copy(
        response.body_mut().as_reader(),
        File::create(&part).map_err(save)?,
        total,
        progress,
    )
    .map_err(save)?;
    let sums = source.sums.map(text).transpose()?;
    if sums.is_some_and(|sums| !listed(&sums, source.name(), &digest)) {
        let _ = fs::remove_file(&part);
        return Err(FetchError::Checksum(source.name().into()));
    }
    fs::rename(&part, to).map_err(save)
}

#[cfg(test)]
mod tests {
    use super::{copy, listed};

    #[test]
    fn a_copy_is_whole_and_reports_each_percent_once() {
        let (mut out, mut seen) = (Vec::new(), Vec::new());

        let digest = copy(&[7_u8; 200][..], &mut out, Some(200), &mut |percent| {
            seen.push(percent);
        });

        assert_eq!(out, [7; 200]);
        assert_eq!(seen, [100]);
        assert!(digest.is_ok_and(|digest| digest != [0; 32]));
    }

    #[test]
    fn only_the_listed_digest_of_the_named_file_is_accepted() {
        let sums = "00ff  other.bin\n0a1b  tiny.q8.tstt\n";

        assert!(listed(sums, "tiny.q8.tstt", &[0x0a, 0x1b]));
        assert!(!listed(sums, "tiny.q8.tstt", &[0x00, 0xff]));
        assert!(!listed(sums, "missing.tstt", &[0x0a, 0x1b]));
    }
}
