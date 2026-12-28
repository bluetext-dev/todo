use std::fs::{DirBuilder, File, OpenOptions};
use std::io::{Read, Result, Seek, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::PathBuf;

use bluetext_loopback_flow::{Flow, Refreshed, Revoked, open_browser, refresh, revoke, sign_in};

use crate::unreached;

const CLIENT: &str = "todo-cli";

/// Who you are, as a refresh token in a file. An empty file is nobody.
pub struct Session {
    pub issuer: String,
    /// The directory that this command has for itself.
    pub dir: PathBuf,
    /// What the command is called here: `todo`, or `todo-dev` in the dev loop.
    pub command: String,
}

impl Session {
    /// Sign in in the browser, and keep the refresh token.
    pub fn login(&self) -> std::result::Result<(), String> {
        let flow = Flow {
            issuer: &self.issuer,
            client_id: CLIENT,
            scopes: "openid profile",
            port: None,
            success_page: None,
        };
        let tokens = sign_in(&flow, |url| {
            println!("Sign in in your browser. If it does not open, go to\n{url}");
            open_browser(url);
        })
        .map_err(|why| format!("You are not signed in: {why}"))?;
        self.open()
            .and_then(|mut file| keep(&mut file, &tokens.refresh))
            .map_err(unkept)?;
        println!("Signed in.");
        Ok(())
    }

    /// Forget the refresh token, here and at the identity server.
    pub fn logout(&self) -> std::result::Result<(), String> {
        let mut file = self.open().map_err(unkept)?;
        let token = kept(&mut file).map_err(unkept)?;
        if !token.is_empty()
            && let Revoked::Unreachable(why) = revoke(&self.issuer, CLIENT, &token)
        {
            return Err(format!("You are still signed in: {why}"));
        }
        keep(&mut file, "").map_err(unkept)?;
        println!("Signed out.");
        Ok(())
    }

    /// A fresh access token. The refresh token that buys it works only once, so the file stays
    /// locked until the next one is in it.
    pub fn access_token(&self) -> std::result::Result<String, String> {
        let mut file = self.open().map_err(unkept)?;
        let token = kept(&mut file).map_err(unkept)?;
        if token.is_empty() {
            return Err(self.signed_out());
        }
        match refresh(&self.issuer, CLIENT, &token) {
            Ok(Refreshed::Renewed {
                access, rotated, ..
            }) => {
                if let Some(token) = rotated {
                    keep(&mut file, &token).map_err(unkept)?;
                }
                Ok(access)
            }
            Ok(Refreshed::CredentialDead) => Err(self.signed_out()),
            Ok(Refreshed::Fault(why)) | Err(why) => Err(unreached(why)),
        }
    }

    pub fn signed_out(&self) -> String {
        format!("You are not signed in. Run `{} login` first.", self.command)
    }

    /// Only you can read the file, and only one command at a time can use it.
    fn open(&self) -> Result<File> {
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&self.dir)?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(self.dir.join("refresh-token"))?;
        file.lock()?;
        Ok(file)
    }
}

fn kept(file: &mut File) -> Result<String> {
    let mut token = String::new();
    file.read_to_string(&mut token)?;
    Ok(token)
}

fn keep(file: &mut File, token: &str) -> Result<()> {
    file.set_len(0)?;
    file.rewind()?;
    file.write_all(token.as_bytes())
}

fn unkept(why: std::io::Error) -> String {
    format!("The session cannot be kept on this machine: {why}")
}
