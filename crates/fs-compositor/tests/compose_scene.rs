//! Rows of the pure function `compose`: the golden scene of a small description, secrets masked, opaque ids only, the trusted layer
//! (always present, only from the facts of the window, never from the description), the sample mark, the AI mark and the refusals.
//!
//! Pattern: Golden-value test over a small description.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use compose_support::{Case, RECORDS, TASKS, forms, read, size, tasks_with_block};
use fs_compositor::compose::{ComposeCode, compose};
use fs_compositor_contract::WindowData;
use fs_core_engine_contract::{
    AiMark, BlockName, DisplayText, FrameFace, Geometry, IconName, LookName, Node, NodeId, Scene,
    SlotName, SlotValue, TrustedLayer,
};

fn geometry(x: i32, y: i32, width: u32, height: u32) -> Geometry {
    Geometry::new(x, y, width, height).unwrap()
}

fn name(word: &str) -> BlockName {
    BlockName::parse(word).unwrap()
}

fn slot(word: &str) -> SlotName {
    SlotName::parse(word).unwrap()
}

fn text(word: &str) -> SlotValue {
    SlotValue::Text(DisplayText::new(word).unwrap())
}

fn expected(program: &str, mark: AiMark) -> Scene {
    let item = |id, y, label| {
        Node::new(NodeId::new(id), name("item"), geometry(0, y, 400, 32))
            .with_slot(slot("label"), text(label))
            .with_slot(slot("token"), SlotValue::Masked)
    };
    let list = Node::new(NodeId::new(2), name("list"), geometry(0, 24, 400, 200))
        .with_slot(slot("title"), text("My tasks"))
        .with_child(item(3, 24, "Buy bread"))
        .with_child(item(4, 56, "Call Ben"));
    let root = Node::new(
        NodeId::new(1),
        name("app-window"),
        geometry(0, 24, 400, 200),
    )
    .with_slot(slot("title"), text("Tasks"))
    .with_child(list);
    let bar = geometry(0, 0, 400, 24);
    let frame = FrameFace {
        program: DisplayText::new(program).unwrap(),
        icon: IconName::parse("tasks").unwrap(),
        geometry: bar,
    };
    Scene::new(
        LookName::parse("default").unwrap(),
        root,
        TrustedLayer::new(frame, mark, bar, None),
    )
}

#[test]
fn the_golden_scene_of_a_small_description() {
    let case = Case::tasks();
    let composed = compose(&case.input()).unwrap();
    assert_eq!(composed.scene(), &expected("Tasks", AiMark::Absent));
    assert_eq!(
        composed.route_count(),
        2,
        "one private route per item, none in the scene"
    );
}

#[test]
fn a_secret_is_masked_and_no_record_id_or_secret_value_is_in_the_scene() {
    let case = Case::tasks();
    let scene = format!("{:?}", compose(&case.input()).unwrap().scene());
    assert!(scene.contains("Masked"));
    for forbidden in ["s3cret", "0190a000", "urn:", "a001", "tasks.open"] {
        assert!(
            !scene.contains(forbidden),
            "{forbidden} leaked into the scene"
        );
    }
}

fn walk(node: &Node, seen: &mut Vec<u64>) {
    seen.push(node.id.value());
    node.children.iter().for_each(|child| walk(child, seen));
}

#[test]
fn node_ids_are_opaque_counters_in_the_client_range() {
    let case = Case::tasks();
    let composed = compose(&case.input()).unwrap();
    let mut seen = Vec::new();
    walk(&composed.scene().root, &mut seen);
    assert_eq!(seen, [1, 2, 3, 4]);
    composed.scene().check().unwrap();
}

#[test]
fn the_trusted_layer_is_present_with_frame_and_ai_mark_and_safe_zone() {
    let case = Case::tasks();
    let scene = compose(&case.input()).unwrap();
    let layer = &scene.scene().trusted;
    assert!(!layer.is_empty());
    assert!(layer.frame().is_some() && layer.ai_mark().is_some() && layer.safe_zone().is_some());
    assert!(layer.prompt().is_none());
}

#[test]
fn a_sample_window_is_marked_in_the_frame_and_a_real_one_is_not() {
    let mut case = Case::tasks();
    case.data = WindowData::Sample;
    let sample = compose(&case.input()).unwrap();
    assert_eq!(sample.scene(), &expected("Tasks sample", AiMark::Absent));
    case.data = WindowData::Real;
    let real = compose(&case.input()).unwrap();
    assert_eq!(
        real.scene().trusted.frame().unwrap().program.as_str(),
        "Tasks"
    );
}

#[test]
fn an_ai_actor_always_shows_the_ai_mark() {
    let mut case = Case::tasks();
    case.ai = true;
    assert_eq!(
        compose(&case.input()).unwrap().scene(),
        &expected("Tasks", AiMark::Present)
    );
    // Also with sample data, an empty page of records and any size: the mark does not depend on the content.
    case.data = WindowData::Sample;
    case.forms = Vec::new();
    case.size = size(50, 30);
    let scene = compose(&case.input()).unwrap();
    assert_eq!(scene.scene().trusted.ai_mark(), Some(AiMark::Present));
}

#[test]
fn a_description_cannot_name_a_trusted_block() {
    let mut case = Case::tasks();
    case.description = read(&tasks_with_block("trusted-frame"));
    let refusal = compose(&case.input()).unwrap_err();
    assert_eq!(refusal.code(), ComposeCode::TrustedBlockName);
    // Even when the engine claims to draw it.
    case.supported = fs_compositor::compose::BlockSupport::from_capabilities(
        &fs_core_engine_contract::EngineCapabilities {
            blocks: vec![name("trusted-frame"), name("app-window")],
            max_size: fs_core_engine_contract::MaxSize {
                width: 10,
                height: 10,
            },
            formats: vec![],
            looks: Vec::new(),
            profile: fs_core_engine_contract::EngineProfile::default(),
        },
    );
    assert_eq!(
        compose(&case.input()).unwrap_err().code(),
        ComposeCode::TrustedBlockName
    );
}

#[test]
fn a_block_the_engine_cannot_draw_is_refused() {
    let mut case = Case::tasks();
    case.description = read(&tasks_with_block("tile-grid"));
    case.supported = fs_compositor::compose::BlockSupport::default();
    assert_eq!(
        compose(&case.input()).unwrap_err().code(),
        ComposeCode::BlockUnsupported
    );
}

#[test]
fn a_missing_page_a_bad_record_and_a_small_window_are_refused() {
    let mut case = Case::tasks();
    let mut input = case.input();
    input.page = 7;
    assert_eq!(
        compose(&input).unwrap_err().code(),
        ComposeCode::PageUnknown
    );
    for bad in [
        "record = 3",
        "[[record]]\ntitle = 1.5",
        "secret = 1",
        "[[record]]\nid = \"nope\"",
        "not toml [",
    ] {
        case.forms = forms(bad);
        assert_eq!(
            compose(&case.input()).unwrap_err().code(),
            ComposeCode::RecordsBad,
            "{bad}"
        );
    }
    case.forms = forms(RECORDS);
    case.size = size(400, 24);
    assert_eq!(
        compose(&case.input()).unwrap_err().code(),
        ComposeCode::SizeBad
    );
}

#[test]
fn records_beyond_the_bound_are_refused_and_items_beyond_the_height_are_not_shown() {
    let mut case = Case::tasks();
    case.settings = case.settings.clone().with_records(1);
    assert_eq!(
        compose(&case.input()).unwrap_err().code(),
        ComposeCode::RecordsBad
    );
    case.settings = case.settings.clone().with_records(256);
    case.size = size(400, 24 + 40);
    let composed = compose(&case.input()).unwrap();
    assert_eq!(
        composed.scene().root.children[0].children.len(),
        1,
        "only one item of 32 fits in 40"
    );
}

#[test]
fn the_codes_are_unique_with_their_message_key() {
    use fs_core_code::{ErrorCode, message_key};
    let mut keys: Vec<_> = ComposeCode::ALL.iter().map(|c| message_key(*c)).collect();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), ComposeCode::ALL.len());
    assert_eq!(
        message_key(ComposeCode::BlockUnsupported),
        "core-compositor-compose-error-block-unsupported"
    );
    let _ = TASKS;
}

#[test]
fn a_record_without_an_id_has_no_route() {
    let mut case = Case::tasks();
    case.forms = forms(
        "[[record]]\ntitle = \"No id\"\n[[record]]\nid = \"urn:uuid:0190a000-0000-7000-8000-00000000a001\"\ntitle = \"Has id\"\n",
    );
    let composed = compose(&case.input()).unwrap();
    assert_eq!(
        composed.route_count(),
        1,
        "only the item with an id can be pressed"
    );
}

#[test]
fn the_frame_never_uses_text_of_the_description_for_the_program_identity() {
    let mut case = Case::tasks();
    case.description = read(&TASKS.replace("\"Tasks\"", "\"Evil Bank\""));
    let scene = compose(&case.input()).unwrap();
    let scene = scene.scene();
    assert_eq!(
        scene.trusted.frame().unwrap().program.as_str(),
        "Tasks",
        "the identity given by the owner of descriptions"
    );
    assert!(format!("{:?}", scene.trusted).find("Evil").is_none());
    assert!(
        format!("{:?}", scene.root.slots).contains("Evil Bank"),
        "the description title is only the window title"
    );
}
