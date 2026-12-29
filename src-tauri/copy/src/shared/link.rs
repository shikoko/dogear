//! The link of an invitation. The page that it opens in a browser is the server's (cloud/src/join.ts), and that page's button
//! opens Dogear with `dogear://join/<the server>/<the code>`.

const OPENS: &str = "dogear://join/";
/// Where Cloudflare puts the servers that Dogear makes. A link can come from anyone, so it can't lead anywhere else.
const THERE: &str = ".workers.dev";

/// Which server an invitation is from, and its code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub at: String,
    pub code: String,
}

/// What you send to someone.
pub fn to_send(at: &str, code: &str) -> String {
    format!("{at}/join/{code}")
}

impl Link {
    /// None for anything that isn't an invitation.
    pub fn read(text: &str) -> Option<Self> {
        let (host, code) = text.strip_prefix(OPENS)?.trim_end_matches('/').split_once('/')?;
        let is_code = code.len() == 32 && code.bytes().all(|it| it.is_ascii_hexdigit());
        let plain = |part: &str| {
            !part.is_empty() && part.bytes().all(|it| it.is_ascii_alphanumeric() || it == b'-') && part.len() <= 63
        };
        let is_there = host.strip_suffix(THERE).is_some_and(|name| name.split('.').all(plain));
        // Only a Dogear that's being built opens one from a server on this PC.
        let is_here =
            cfg!(debug_assertions) && host.strip_prefix("127.0.0.1:").is_some_and(|port| port.parse::<u16>().is_ok());
        let at = if is_here { format!("http://{host}") } else { format!("https://{host}") };
        (is_code && (is_there || is_here)).then(|| Self { at, code: code.into() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_invitation_is_one() {
        let code = "43eb945171374b039fb3da0191f5b5e0";
        let read = |host: &str| Link::read(&format!("dogear://join/{host}/{code}")).map(|link| link.at);
        assert_eq!(read("dogear-ab2.ana.workers.dev").as_deref(), Some("https://dogear-ab2.ana.workers.dev"));
        assert_eq!(Link::read(&format!("dogear://join/a.workers.dev/{code}/")).unwrap().code, code);
        for other in [
            "example.com",
            "workers.dev",
            ".workers.dev",
            "a.workers.dev.example.com",
            "me@a.workers.dev",
            "a.workers.dev:80",
            "a b.workers.dev",
            "example.com#.workers.dev",
            "example.com?.workers.dev",
            "a..workers.dev",
            "127.0.0.1:x",
        ] {
            assert_eq!(read(other), None, "{other}");
        }
        for other in ["", "mcp", "dogear://", "dogear://join/a.workers.dev", "dogear://join/a.workers.dev/short"] {
            assert_eq!(Link::read(other), None, "{other}");
        }
        assert!(Link::read(&format!("https://a.workers.dev/join/{code}")).is_none());
    }
}
