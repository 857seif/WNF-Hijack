use std::io::Read;
use std::sync::mpsc::Sender;
use std::time::Duration;

pub fn fetch_list(url: String, tx: Sender<Result<String, String>>) {
    std::thread::spawn(move || {
        let r = (|| -> Result<String, String> {
            if !(url.starts_with("https://") || url.starts_with("http://")) {
                return Err("URL must start with http:// or https://".into());
            }
            let agent = ureq::AgentBuilder::new()
                .timeout(Duration::from_secs(20))
                .user_agent("WNFlens read-only fetch")
                .build();
            let resp = agent.get(&url).call().map_err(|e| e.to_string())?;
            let mut s = String::new();
            resp.into_reader().take(2_000_000).read_to_string(&mut s).map_err(|e| e.to_string())?;
            Ok(s)
        })();
        let _ = tx.send(r);
    });
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore]
    fn fetch_local() {
        let url = std::env::var("WNFLENS_URL").unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        super::fetch_list(url, tx);
        let r = rx.recv().unwrap().unwrap();
        assert_eq!(crate::known::parse_names_file(&r).len(), 2);
    }

    #[test]
    fn rejects_bad_scheme() {
        let (tx, rx) = std::sync::mpsc::channel();
        super::fetch_list("file:///etc/passwd".into(), tx);
        assert!(rx.recv().unwrap().is_err());
    }
}
