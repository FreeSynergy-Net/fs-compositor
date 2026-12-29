//! Shared helpers of the compose tests: a small description with a list, a secret field and an activate action, records in the format of
//! the compose reader, the settings, the face and the engine's blocks.
//!
//! Pattern: Test fixture builder.
//!
//! Written with AI help (Claude Sonnet 5.5).
#![allow(dead_code)] // each test file uses a part

use fs_compositor::compose::{
    BlockSupport, ComposeInput, ComposeSettings, LiveTexts, MenuState, ProgramIdentity,
};
use fs_compositor::description::{Description, KnownBlocks, ReadLimits, read_description};
use fs_compositor_contract::{Size, SizeCeiling, WindowData};
use fs_compositor_sources::FormData;
use fs_core_engine_contract::{
    BlockName, DisplayText, EngineCapabilities, FrameFormat, IconName, MaxSize,
};
use fs_core_value::Reference;

pub const BLOCKS: [&str; 9] = [
    "app-window",
    "workbench",
    "split",
    "tabs",
    "item",
    "list",
    "empty-state",
    "tile-grid",
    "form-field",
];

/// A description of a task list: one source, a list with two bound fields (one is a secret in the records) and an activate action.
pub const TASKS: &str = r#"
schema = 4
kind = "frontend"
id = "tasks-list"
extends = "net.freesynergy.Tasks"
title = "tasks-title"

[[source]]
elem = "source:1"
n = 1
contract = "tasks@>=0.0.1, <0.2.0"
type = "Task"
scope = "all"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "block:main/list"
at = "list"
block = "list"
source = 1
title = "tasks-heading"

[[page.place.bind]]
elem = "bind:list/1"
slot = "label"
nth = 0
field = "title"
role = "display"

[[page.place.bind]]
elem = "bind:list/2"
slot = "token"
nth = 1
field = "token"
role = "display"

[[action]]
elem = "action:open"
at = "block:main/list"
trigger = "activate"
source = 1
command = "tasks.open"
confirm = "confirm"

[[message]]
elem = "message:title"
key = "tasks-title"
lang = "en"
text = "Tasks"

[[message]]
elem = "message:heading"
key = "tasks-heading"
lang = "en"
text = "My tasks"
"#;

/// The same page with the block named like a trusted block.
pub fn tasks_with_block(block: &str) -> String {
    TASKS.replace("block = \"list\"", &format!("block = \"{block}\""))
}

pub const TASK_ID_1: &str = "urn:uuid:0190a000-0000-7000-8000-00000000a001";
pub const TASK_ID_2: &str = "urn:uuid:0190a000-0000-7000-8000-00000000a002";

/// Two task records; the field `token` is listed as a secret.
pub const RECORDS: &str = r#"
secret = ["token"]

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-00000000a001"
title = "Buy bread"
token = "s3cret-one"

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-00000000a002"
title = "Call Ben"
token = "s3cret-two"
"#;

pub fn read(text: &str) -> Description {
    let known = KnownBlocks::from_names([
        "list",
        "tile-grid",
        "empty-state",
        "trusted-frame",
        "banner",
    ])
    .unwrap();
    read_description(text, &known, ReadLimits::default()).expect("the description reads")
}

pub fn task_form() -> Reference {
    Reference::parse("urn:fs:form:task").unwrap()
}

pub fn forms(page: &str) -> Vec<FormData> {
    vec![FormData {
        form: task_form(),
        pages: vec![page.as_bytes().to_vec()],
    }]
}

pub fn supported() -> BlockSupport {
    BlockSupport::from_capabilities(&EngineCapabilities {
        blocks: BLOCKS
            .iter()
            .map(|b| BlockName::parse(b).unwrap())
            .collect(),
        max_size: MaxSize {
            width: 4096,
            height: 4096,
        },
        formats: vec![FrameFormat::Png],
        looks: Vec::new(),
        profile: fs_core_engine_contract::EngineProfile::default(),
    })
}

pub fn face() -> ProgramIdentity {
    ProgramIdentity {
        program: DisplayText::new("Tasks").unwrap(),
        icon: IconName::parse("tasks").unwrap(),
    }
}

pub fn size(width: u32, height: u32) -> Size {
    Size::new(width, height, SizeCeiling::new(4096).unwrap()).unwrap()
}

/// What a test may vary: the description, the forms, the data and the actor.
pub struct Case {
    pub description: Description,
    pub forms: Vec<FormData>,
    pub supported: BlockSupport,
    pub face: ProgramIdentity,
    pub settings: ComposeSettings,
    pub data: WindowData,
    pub ai: bool,
    pub size: Size,
    pub views: LiveTexts,
    pub menu: MenuState,
}

impl Case {
    pub fn tasks() -> Self {
        Self {
            description: read(TASKS),
            forms: forms(RECORDS),
            supported: supported(),
            face: face(),
            settings: ComposeSettings::standard(),
            data: WindowData::Real,
            ai: false,
            size: size(400, 224),
            views: LiveTexts::none(),
            menu: MenuState::default(),
        }
    }

    pub fn input(&self) -> ComposeInput<'_> {
        ComposeInput {
            description: &self.description,
            page: 0,
            forms: &self.forms,
            views: &self.views,
            supported: &self.supported,
            size: self.size,
            data: self.data,
            face: &self.face,
            actor: if self.ai {
                fs_compositor::windows::ActorKind::Ai
            } else {
                fs_compositor::windows::ActorKind::Starter
            },
            settings: &self.settings,
            menu: &self.menu,
        }
    }
}

/// A description with a nested menu (a menu, a command below it and a deeper one) and one source.
pub const NESTED: &str = r#"
schema = 4
kind = "frontend"
id = "nested-menu"
extends = "net.freesynergy.Tasks"
title = "nested-title"

[[source]]
elem = "source:1"
n = 1
contract = "tasks@>=0.0.1, <0.2.0"
type = "Task"
scope = "all"

[[menu]]
elem = "menu:1"
kind = "menu"
label = "nested-file"
on = "selected"

[[menu.entries]]
elem = "menu:1.0"
kind = "command"
label = "nested-open"
source = 1
command = "tasks.open"

[[menu.entries]]
elem = "menu:1.1"
kind = "menu"
label = "nested-more"

[[menu.entries.entries]]
elem = "menu:1.1.0"
kind = "command"
label = "nested-deep"
source = 1
command = "tasks.deep"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "block:main/note"
at = "note"
block = "text"

[[message]]
elem = "message:title"
key = "nested-title"
lang = "en"
text = "Nested"
"#;

/// The support for the named blocks (every block the engine lists is a name).
pub fn menu_blocks(names: &[&str]) -> BlockSupport {
    BlockSupport::from_capabilities(&EngineCapabilities {
        blocks: names.iter().map(|b| BlockName::parse(b).unwrap()).collect(),
        max_size: MaxSize {
            width: 4096,
            height: 4096,
        },
        formats: vec![FrameFormat::Png],
        looks: Vec::new(),
        profile: fs_core_engine_contract::EngineProfile::default(),
    })
}
