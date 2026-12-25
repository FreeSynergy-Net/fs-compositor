//! Shared fakes of the rows: a real dev folder, a module service on a real Unix socket (the connector's own `serve`), a starter that
//! starts that service on a thread, and fakes of the four ports (door, window table, minter, clock).
//!
//! Pattern: Test Double - the folder, the socket and the framing are real; the process of the service is a thread, and the stamp rule is
//! made up (the stamp bytes are the id of the connection) because the door is another repo.

#![cfg(unix)]
#![allow(dead_code)]

pub mod ports;
pub mod rig;

pub use ports::{FakeAdmission, FakeMinter, FakeOwners, TestClock};

use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use capnp::message::Builder;
use fs_core_compositor_module_link::{Actor, Caller, Subject};
use fs_core_compositor_sources::{ModuleName, WindowId};
use fs_core_connector::frame::FrameError;
use fs_core_connector::{
    Accepted, Answer, Audit, Checker, ConnectionFacts, Handler, RealPeers, Signed, accept, serve,
};
use fs_core_contract::module_capnp::module::{hello_results, page_results};
use fs_core_contract::{Answer as Wire, Word, encode_answer, split_call};
use fs_core_module::run::{Child, Held, StartSpec, Starter};
use fs_core_value::ObjectId;

pub fn module_name(text: &str) -> ModuleName {
    ModuleName::parse(text).unwrap()
}

pub fn window(byte: u8) -> WindowId {
    WindowId(object_id(byte))
}

pub fn subject() -> Subject {
    Subject("person-1".to_owned())
}

/// The caller of a word of the actor `name` for the one subject of the tests.
pub fn caller(name: &str) -> Caller {
    Caller {
        subject: subject(),
        actor: Actor(name.to_owned()),
    }
}

/// The starter's word.
pub fn starter() -> Caller {
    caller("starter")
}

/// An AI's word.
pub fn ai() -> Caller {
    caller("ai-seat")
}

/// What the fake service says: its level and how many pages a form has (the cursor of a page is its number).
#[derive(Clone, Debug)]
pub struct Behaviour {
    pub level: u32,
    pub pages: u8,
    /// The service refuses every `page` call.
    pub refuse_page: bool,
    /// The service listens only after this time (a cold start).
    pub listen_after: Duration,
    /// The service listens only once this many starts have begun (a rendezvous: it proves that starts overlap; 0 = no wait). A failure
    /// guard of ten seconds ends the wait.
    pub wait_for_starts: u32,
}

impl Default for Behaviour {
    fn default() -> Self {
        Self {
            level: 1,
            pages: 2,
            refuse_page: false,
            listen_after: Duration::ZERO,
            wait_for_starts: 0,
        }
    }
}

/// Counts of what the service saw.
#[derive(Default)]
pub struct Seen {
    pub starts: AtomicU32,
    pub page_calls: AtomicU32,
}

struct Rule;

impl Checker for Rule {
    type Verified = ();
    type Reason = &'static str;

    fn check(&self, facts: &ConnectionFacts, signed: Option<&Signed>) -> Result<(), &'static str> {
        match signed {
            Some(s) if s.bytes == facts.connection.as_bytes() => Ok(()),
            _ => Err("stamp"),
        }
    }
}

struct Words {
    behaviour: Behaviour,
    seen: Arc<Seen>,
}

fn message_bytes(message: &Builder<capnp::message::HeapAllocator>) -> Vec<u8> {
    let mut bytes = Vec::new();
    capnp::serialize::write_message(&mut bytes, message).unwrap();
    bytes
}

impl Handler<()> for Words {
    fn handle(&self, (): &(), body: &[u8]) -> Answer {
        let Ok((word, args)) = split_call(body) else {
            return Answer::Refused("word-unknown");
        };
        let mut message = Builder::new_default();
        match word {
            Word::Hello => {
                let mut root = message.init_root::<hello_results::Builder<'_>>();
                root.set_level(self.behaviour.level);
                root.set_provider("fake");
            }
            Word::Page => {
                self.seen.page_calls.fetch_add(1, Ordering::SeqCst);
                if self.behaviour.refuse_page {
                    return Answer::Refused("refused");
                }
                let params = capnp::serialize::read_message(
                    &mut &args[..],
                    capnp::message::ReaderOptions::new(),
                )
                .unwrap();
                let params = params
                    .get_root::<fs_core_contract::module_capnp::module::page_params::Reader<'_>>()
                    .unwrap();
                let at = params.get_cursor().unwrap().get_opaque().unwrap();
                let at = at.first().copied().unwrap_or(0);
                let root = message.init_root::<page_results::Builder<'_>>();
                let mut page = root.init_page();
                page.reborrow().init_records(0);
                if at + 1 < self.behaviour.pages {
                    page.init_next().set_opaque(&[at + 1]);
                }
            }
            _ => return Answer::Refused("word-not-served"),
        }
        Answer::Body(encode_answer(Wire::Ok(&message_bytes(&message))))
    }
}

struct Quiet;

impl Audit for Quiet {
    fn refused(&self, _: &ConnectionFacts, _: &dyn std::fmt::Debug) {}
    fn declined(&self, _: &ConnectionFacts, _: &str) {}
    fn dropped(&self, _: &ConnectionFacts, _: &FrameError) {}
}

fn serve_one(stream: UnixStream, words: &Words) {
    let accepted: Accepted = accept(&stream, &RealPeers).unwrap();
    let mut stream = stream;
    let _ = serve(&mut stream, &accepted, &Rule, words, &Quiet);
}

/// A fake service on a real socket: every connection is served on a thread of its own.
pub fn listen(socket: &Path, behaviour: Behaviour, seen: Arc<Seen>) {
    let listener = UnixListener::bind(socket).unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let words = Words {
                behaviour: behaviour.clone(),
                seen: Arc::clone(&seen),
            };
            std::thread::spawn(move || serve_one(stream, &words));
        }
    });
}

/// How the fake starter treats a start.
#[derive(Clone, Debug)]
pub enum Start {
    Listens(Behaviour),
    /// The process starts and is gone at once.
    Dies,
}

pub struct FakeStarter {
    pub how: Start,
    pub seen: Arc<Seen>,
}

struct FakeChild(Arc<AtomicBool>);

impl Child for FakeChild {
    fn alive(&mut self) -> bool {
        self.0.load(Ordering::SeqCst)
    }

    fn end(&mut self, _grace: Duration) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl Starter for FakeStarter {
    fn start(&self, spec: &StartSpec) -> io::Result<Box<dyn Child>> {
        self.seen.starts.fetch_add(1, Ordering::SeqCst);
        let alive = Arc::new(AtomicBool::new(true));
        match &self.how {
            Start::Dies => alive.store(false, Ordering::SeqCst),
            Start::Listens(behaviour) => {
                let (socket, behaviour, seen) = (
                    spec.socket.clone(),
                    behaviour.clone(),
                    Arc::clone(&self.seen),
                );
                std::thread::spawn(move || {
                    std::thread::sleep(behaviour.listen_after);
                    let guard = std::time::Instant::now();
                    while seen.starts.load(Ordering::SeqCst) < behaviour.wait_for_starts
                        && guard.elapsed() < Duration::from_secs(10)
                    {
                        std::thread::sleep(Duration::from_millis(2));
                    }
                    listen(&socket, behaviour, seen);
                });
            }
        }
        Ok(Box::new(FakeChild(alive)))
    }

    fn hold(&self, _pid: u32) -> io::Result<Box<dyn Held>> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }
}

/// A private temporary folder under the target folder of the build (never `/tmp`).
pub fn scratch() -> tempfile::TempDir {
    tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap()
}

/// Writes a module folder into `root`: `module.toml`, `forms.toml` (one form `tasks` at 1.0.0 unless `forms` is given) and an executable
/// `service` with the text `program`.
pub fn module(root: &Path, name: &str, forms: &str, program: &str) -> PathBuf {
    let home = root.join(name);
    std::fs::create_dir(&home).unwrap();
    std::fs::write(
        home.join("module.toml"),
        format!("name = \"{name}\"\nversion = \"1.0.0\"\n"),
    )
    .unwrap();
    std::fs::write(home.join("forms.toml"), forms).unwrap();
    std::fs::write(home.join("service"), program).unwrap();
    std::fs::set_permissions(home.join("service"), std::fs::Permissions::from_mode(0o755)).unwrap();
    home
}

/// The forms file with one form `tasks` at 1.0.0.
pub const ONE_FORM: &str = "[[form]]\nname = \"tasks\"\nversion = \"1.0.0\"\n";

/// An object id of version 7 made of `byte`.
fn object_id(byte: u8) -> ObjectId {
    let mut bytes = [byte; 16];
    bytes[6] = 0x70;
    bytes[8] = 0x80;
    ObjectId::from_bytes(bytes).unwrap()
}
