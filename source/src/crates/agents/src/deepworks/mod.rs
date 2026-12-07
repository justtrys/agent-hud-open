//! DeepWorks Desktop 1.5.5 on macOS runs OpenCode with a private data home.
//! Only its current engine database owns its usage. The app keeps backups
//! and server traces elsewhere that can describe the same calls.
use crate::brand::{Brand, Engine, Kind, Sessions};
use crate::{Agent, Discovery, Location, PerOs, Source, Support};

const DATABASE: Location = Location::app_data(
    &["com.deepexi.deepworks"],
    "deepworks-engine-data/xdg/data/opencode/opencode.db",
);
static SOURCES: [Source; 1] = [Source {
    reads_as: "deepworks",
    location: DATABASE,
}];
static DISCOVERY: Discovery = Discovery {
    apps: &["DeepWorks"],
    bundles: &["com.deepexi.deepworks"],
    usage_files: &[DATABASE],
    ..Discovery::NONE
};

pub static AGENT: Agent = Agent {
    id: "deepworks",
    name: "DeepWorks",
    sessions: true,
    hooks: None,
    observer: None,
    channel: None,
    program: None,
    replies: None,
    acp: None,
    turns: None,
    items: None,
    sources: PerOs {
        macos: Support::Verified(&SOURCES),
        windows: Support::Unsupported("DeepWorks session storage has not been verified on Windows"),
        linux: Support::Unsupported("DeepWorks session storage has not been verified on Linux"),
    },
    discovery: &DISCOVERY,
};

pub static STORE: crate::opencode::Store = crate::opencode::Store {
    agent: &AGENT,
    database: "opencode.db",
    legacy: false,
    copies: None,
    imports: &[],
};

pub static BRAND: Brand = Brand {
    id: "deepworks",
    name: "DeepWorks",
    engines: &[Engine {
        kind: Kind::Desktop,
        id: "deepworks",
        name: "DeepWorks",
        found: &DISCOVERY,
        // The database records usage, with no live turn or permission signal.
        ways: &[],
        fittings: &[],
    }],
    sessions: Sessions::Apart,
    agents: None,
    quota: &[],
};
