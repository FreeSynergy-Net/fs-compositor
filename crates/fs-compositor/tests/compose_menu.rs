//! Rows of the menu in the pure function `compose`: a disabled line disables every line below it (no route for a command there), the
//! lines below a closed line do not exist, a menu nested deeper than the setting `menu_depth` is refused and an engine without the menu
//! blocks gets the named fallbacks. The rows of the shortcuts are in `compose_menu_keys`.
//!
//! Pattern: Example-based rows over `compose` with a window-local `MenuState`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use compose_support::{Case, NESTED, menu_blocks};
use fs_compositor::compose::{BlockSupport, ComposeCode, ComposeSettings, MenuState, compose};
use fs_compositor::description::{ElementId, KnownBlocks, ReadLimits, read_description};
use fs_core_engine_contract::{BlockName, EngineCapabilities, FrameFormat, MaxSize};

fn id(word: &str) -> ElementId {
    ElementId::parse(word).unwrap()
}

fn case(menu: MenuState) -> (Case, MenuState) {
    let mut case = Case::tasks();
    let known = KnownBlocks::from_names(["app-window", "text"]).unwrap();
    case.description = read_description(NESTED, &known, ReadLimits::default()).unwrap();
    case.forms = Vec::new();
    case.supported = BlockSupport::from_capabilities(&EngineCapabilities {
        blocks: ["app-window", "text", "menu-bar", "menu-entry"]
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
    });
    (case, menu)
}

fn routes(menu: MenuState, settings: ComposeSettings) -> Result<usize, ComposeCode> {
    let (mut case, menu) = case(menu);
    case.settings = settings;
    case.menu = menu;
    compose(&case.input())
        .map(|composed| composed.route_count())
        .map_err(|refusal| refusal.code())
}

#[test]
fn a_disabled_line_disables_every_line_below_it() {
    let open = vec![id("menu:1")];
    let disabled = MenuState {
        selected: false,
        open: open.clone(),
        ..MenuState::default()
    };
    assert_eq!(routes(disabled, ComposeSettings::standard()), Ok(0));
    let enabled = MenuState {
        selected: true,
        open,
        ..MenuState::default()
    };
    assert_eq!(
        routes(enabled, ComposeSettings::standard()),
        Ok(1),
        "with a selection the command below the line has its route (the menu line below it is an opener, not a route)"
    );
}

#[test]
fn the_lines_below_a_closed_line_have_no_node_and_no_route() {
    let closed = MenuState {
        selected: true,
        open: Vec::new(),
        ..MenuState::default()
    };
    assert_eq!(routes(closed, ComposeSettings::standard()), Ok(0));
}

#[test]
fn a_menu_nested_deeper_than_the_setting_is_refused() {
    let open = MenuState {
        selected: true,
        open: vec![id("menu:1"), id("menu:1.1")],
        ..MenuState::default()
    };
    assert_eq!(
        routes(open.clone(), ComposeSettings::standard().with_menu_depth(2)),
        Err(ComposeCode::MenuTooDeep)
    );
    assert_eq!(
        routes(open, ComposeSettings::standard().with_menu_depth(3)),
        Ok(2)
    );
}

fn walk(node: &fs_core_engine_contract::Node, out: &mut Vec<String>) {
    out.push(node.block.as_str().to_owned());
    node.children.iter().for_each(|child| walk(child, out));
}

fn node_blocks(supported: &[&str]) -> Result<Vec<String>, ComposeCode> {
    let known = KnownBlocks::from_names(["app-window", "text"]).unwrap();
    let mut case = Case::tasks();
    case.description = read_description(NESTED, &known, ReadLimits::default()).unwrap();
    case.forms = Vec::new();
    case.supported = menu_blocks(supported);
    case.menu = MenuState {
        selected: true,
        open: vec![id("menu:1")],
        ..MenuState::default()
    };
    let composed = compose(&case.input()).map_err(|refusal| refusal.code())?;
    let mut all = Vec::new();
    walk(&composed.scene().root, &mut all);
    Ok(all)
}

#[test]
fn m4_an_engine_without_the_menu_blocks_gets_the_named_fallbacks_and_never_a_block_it_lacks() {
    let blocks = node_blocks(&["app-window", "text", "list", "item"]).unwrap();
    assert!(
        blocks.iter().any(|b| b == "list"),
        "the bar as a list: {blocks:?}"
    );
    assert!(
        blocks.iter().any(|b| b == "item"),
        "the entries as items: {blocks:?}"
    );
    assert!(!blocks.iter().any(|b| b.starts_with("menu-")), "{blocks:?}");
    let with = node_blocks(&[
        "app-window",
        "text",
        "menu-bar",
        "menu-entry",
        "list",
        "item",
    ])
    .unwrap();
    assert!(with.iter().any(|b| b == "menu-bar") && with.iter().any(|b| b == "menu-entry"));
}

#[test]
fn m4_no_block_and_no_fallback_is_refused_with_a_code() {
    assert_eq!(
        node_blocks(&["app-window", "text"]),
        Err(ComposeCode::BlockUnsupported)
    );
    assert_eq!(
        node_blocks(&["app-window", "text", "list"]),
        Err(ComposeCode::BlockUnsupported),
        "the entries have no fallback either"
    );
}

fn menu_entry_widths(settings: ComposeSettings) -> Vec<u32> {
    fn collect(node: &fs_core_engine_contract::Node, out: &mut Vec<u32>) {
        if node.block.as_str() == "menu-entry" {
            out.push(node.geometry.width());
        }
        node.children.iter().for_each(|child| collect(child, out));
    }
    let (mut case, _) = case(MenuState::default());
    case.settings = settings;
    case.menu = MenuState {
        selected: true,
        open: vec![id("menu:1")],
        ..MenuState::default()
    };
    let composed = compose(&case.input()).unwrap();
    let mut widths = Vec::new();
    collect(&composed.scene().root, &mut widths);
    widths
}

#[test]
fn the_lines_below_an_entry_take_the_wider_of_the_entry_and_the_panel_setting() {
    let widths = menu_entry_widths(ComposeSettings::standard());
    assert_eq!(widths[0], 120, "the entry of the bar keeps its own width");
    assert!(widths.len() > 1 && widths[1..].iter().all(|w| *w == 200));
    let narrow = menu_entry_widths(ComposeSettings::standard().with_menu_panel_width(50));
    assert!(
        narrow.iter().all(|w| *w == 120),
        "never narrower than the entry"
    );
    let wide = menu_entry_widths(ComposeSettings::standard().with_menu_panel_width(0));
    assert!(
        wide.iter().all(|w| *w == 120),
        "a width of 0 is raised to 1"
    );
}
