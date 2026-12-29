//! The real server on this computer (cloud/tests/serve.ts), for the tests of what goes there and comes from there.

#![allow(dead_code, reason = "each test uses some of it")]

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};

use dogear_copy::round::Copying;
use dogear_copy::server::Server;
use dogear_copy::version::can_set_up;
use image::{Rgb, RgbImage};
use serde_json::{Value, json};

/// The server, an AI that's let in, and a stand-in for Cloudflare.
pub struct There {
    node: Child,
    lines: BufReader<std::process::ChildStdout>,
    pub places: Value,
}

impl There {
    /// None if the server wasn't built.
    pub fn start() -> Option<Self> {
        if !can_set_up() {
            eprintln!("Nothing is tested, as the server isn't built: npm run cloud:build");
            return None;
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut node = Command::new("node")
            .args(["--disable-warning=ExperimentalWarning", "cloud/tests/serve.ts"])
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let lines = BufReader::new(node.stdout.take().unwrap());
        let mut there = Self { node, lines, places: Value::Null };
        there.places = there.next();
        Some(there)
    }

    fn next(&mut self) -> Value {
        let mut line = String::new();
        self.lines.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }

    pub fn say(&mut self, what: &Value) -> Value {
        writeln!(self.node.stdin.as_mut().unwrap(), "{what}").unwrap();
        self.next()
    }

    /// What a tool says to the AI.
    pub fn ai(&mut self, tool: &str, with: &Value) -> String {
        let said = self.say(&json!({ "tool": tool, "with": with }));
        assert_eq!(said["worked"], true, "{said}");
        said["text"].as_str().unwrap().into()
    }

    pub fn place(&self, name: &str) -> &str {
        self.places[name].as_str().unwrap()
    }

    pub fn server(&self) -> Server {
        Server::new(self.place("address"), self.place("secret")).unwrap()
    }

    pub fn copying(&self) -> Copying {
        Copying::new(self.server())
    }
}

impl Drop for There {
    fn drop(&mut self) {
        drop(self.node.stdin.take());
        let _ = self.node.wait();
    }
}

/// One that hardly gets smaller as a file, like a real one.
pub fn picture(to: &Path, seed: u32) {
    let noise = |x: u32, y: u32| (x.wrapping_mul(7919) ^ y.wrapping_mul(104_729) ^ seed).wrapping_mul(2_654_435_761);
    let picture = RgbImage::from_fn(300, 200, |x, y| {
        let [a, b, c, _] = noise(x, y).to_be_bytes();
        Rgb([a, b, c])
    });
    picture.save(to).unwrap();
}

/// Sends a picture as an AI does, and gives the name it has there.
pub fn send(there: &mut There, picture: &Path) -> String {
    let bytes = fs::read(picture).unwrap();
    let words = there.ai("send_files", &json!({ "files": [{ "name": "after.png", "size": bytes.len() }] }));
    let link = words.split(['"', '\'', ' ', '\n', '`']).find(|word| word.starts_with("http")).unwrap();
    let answer = reqwest::blocking::Client::new().put(link).body(bytes).send().unwrap();
    assert!(answer.status().is_success(), "{}", answer.status());
    words
        .split('`')
        .find(|word| Path::new(word).extension().is_some_and(|it| it == "png") && *word != "after.png")
        .unwrap()
        .into()
}
