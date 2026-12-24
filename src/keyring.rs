use keyring::Entry;

const SERVICE: &str = "my-telnet-client";

pub fn account(user: &str, host: &str, port: u16) -> String {
    format!("{user}@{host}:{port}")
}

pub fn save_password(acct: &str, pass: &str) -> keyring::Result<()> {
    Entry::new(SERVICE, acct)?.set_password(pass)
}

pub fn load_password(acct: &str) -> keyring::Result<Option<String>> {
    match Entry::new(SERVICE, acct)?.get_password() {
        Ok(p) => Ok(Some(p)),
        Err(keyring::Error::NoEntry) => Ok(None), // nothing saved yet
        Err(e) => Err(e),
    }
}

pub fn delete_password(acct: &str) -> keyring::Result<()> {
    match Entry::new(SERVICE, acct)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e),
    }
}
