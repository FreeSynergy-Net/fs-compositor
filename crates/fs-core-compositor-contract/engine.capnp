# The six words of the display engine, spelled as data. The contract in Rust is the trait `Engine` of this crate; the two say the same.
# Only data: no field is a permission or a capability, the proof of the actor travels on the connection. No word to act, none to undo.
# Written with AI help (Claude Sonnet 5.5).
# Status and events answer only the windows of the subject of the stamp; a window of another subject is window-unknown.
# Not yet compiled: the workspace has no capnp codegen step (the Rust code of the other interface crates is generated and committed there).

@0xd3a1f0c27e5b8a41;

struct Reference { text @0 :Text; }          # an IRI; typed ids are References or object ids on the wire
struct ObjectId { bytes @0 :Data; }          # 16 bytes, UUIDv7
struct PersonRef { id @0 :Reference; art @1 :UInt8; }

struct Position { x @0 :Int32; y @1 :Int32; }
struct Size { width @0 :UInt32; height @1 :UInt32; }      # checked on receipt: 1 .. ceiling, ceiling <= 16384
struct Placement { position @0 :Position; hasPosition @1 :Bool; size @2 :Size; hasSize @3 :Bool; }

struct Target {
  kind @0 :Reference;
  record @1 :ObjectId;   hasRecord @2 :Bool;
  frontend @3 :Reference; hasFrontend @4 :Bool;
  program @5 :Reference;  hasProgram @6 :Bool;
}

enum WindowData { real @0; sample @1; }
enum WindowExit { failed @0; ok @1; usage @2; contract @3; }   # failure first: an unset field reads as failure
enum EngineReadiness { starting @0; ready @1; stopping @2; }

struct WindowState {
  frontend @0 :Reference;
  target @1 :Target;
  scope @2 :Reference;
  position @3 :Position;
  size @4 :Size;
  data @5 :WindowData;
}

struct StartView { form @0 :Reference; record @1 :ObjectId; hasRecord @2 :Bool; }   # a form to show; no act, no permission
struct Closed { state @0 :WindowState; exit @1 :WindowExit; }

struct OpenWindow {
  frontend @0 :Reference;
  actor @1 :PersonRef;                       # required
  placement @2 :Placement;  hasPlacement @3 :Bool;
  restore @4 :WindowState;  hasRestore @5 :Bool;
  data @6 :WindowData;
  startView @7 :StartView;  hasStartView @8 :Bool;
}

enum PictureFormat { jpegXl @0; png @1; }
struct Picture { format @0 :PictureFormat; size @1 :Size; bytes @2 :Data; }

enum EngineKind { inProcess @0; remote @1; }
struct WindowStatus { window @0 :ObjectId; frontend @1 :Reference; actor @2 :PersonRef; state @3 :WindowState; busy @4 :Bool; }
struct EngineStatus { readiness @0 :EngineReadiness; engines @1 :List(EngineKind); windows @2 :List(WindowStatus); }

struct EventCursor { number @0 :UInt64; }
struct EventBatch { events @0 :List(EngineEvent); next @1 :EventCursor; }   # next: where to poll from next time (counts only the subject's own events; one sequence and one ring per subject)
struct EngineEvent {
  union {
    windowOpened @0 :WithState;
    windowClosed @1 :WithExit;
    windowMoved @2 :WithState;
    windowWantsTarget @3 :WantsTarget;
  }
  struct WithState { window @0 :ObjectId; state @1 :WindowState; }
  struct WithExit { window @0 :ObjectId; state @1 :WindowState; exit @2 :WindowExit; }
  struct WantsTarget { window @0 :ObjectId; target @1 :Target; }
}

struct Param { key @0 :Text; union { text @1 :Text; number @2 :UInt64; } }
struct Refusal { code @0 :Text; params @1 :List(Param); }   # code: the kebab-case name of EngineCode, prefix core-compositor-contract-error-
struct Refused { refusal @0 :Refusal; }

interface Engine {
  open @0 (request :OpenWindow) -> (window :ObjectId, refused :Refused, hasRefused :Bool);
  openTarget @1 (window :ObjectId, hasWindow :Bool, target :Target) -> (window :ObjectId, refused :Refused, hasRefused :Bool);
  render @2 (target :Target, size :Size, look :Reference) -> (picture :Picture, refused :Refused, hasRefused :Bool);
  raise @3 (window :ObjectId) -> (refused :Refused, hasRefused :Bool);
  close @4 (window :ObjectId) -> (closed :Closed, refused :Refused, hasRefused :Bool);
  status @5 () -> (status :EngineStatus);
  events @6 (since :EventCursor) -> (batch :EventBatch, refused :Refused, hasRefused :Bool);   # an old cursor answers refusal event-gap
}
