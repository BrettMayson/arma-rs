use std::path::Path;

use super::stack::ArmaContextStackTrace;

static EMPTY_STACK: ArmaContextStackTrace = ArmaContextStackTrace { lines: Vec::new() };

/// Read a C string, replacing invalid UTF-8 and treating null as empty
fn lossy_cstr(ptr: *const libc::c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { std::ffi::CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}

#[repr(C)]
struct RawArmaCallContext {
    pub steam_id: u64,
    pub source: *const libc::c_char,
    pub mission: *const libc::c_char,
    pub server: *const libc::c_char,
    pub remote_exec_owner: i16,
    pub call_stack: Option<*const super::stack::RawContextStackTrace>,
}

impl RawArmaCallContext {
    fn from_arma(args: *mut *mut i8, count: libc::c_int) -> Self {
        let args_index = |offset: usize| unsafe { args.add(offset).read_unaligned() };

        let steam_id = unsafe { (args_index(0) as *const u64).read_unaligned() };
        let source = args_index(1) as *const libc::c_char;
        let mission = args_index(2) as *const libc::c_char;
        let server = args_index(3) as *const libc::c_char;
        let remote_exec_owner = unsafe { (args_index(4) as *const i16).read_unaligned() };

        let call_stack = if count > 5 {
            let stack = args_index(5) as *const super::stack::RawContextStackTrace;
            Some(stack)
        } else {
            None
        };

        Self {
            steam_id,
            source,
            mission,
            server,
            remote_exec_owner,
            call_stack,
        }
    }
}

pub trait StackRequest {}

#[derive(Default)]
pub struct WithStackTrace;
impl StackRequest for WithStackTrace {}

pub struct WithoutStackTrace;
impl StackRequest for WithoutStackTrace {}

/// Context of the callExtension, provided by Arma.
pub type CallContext = ArmaCallContext<WithoutStackTrace>;
/// Context of the callExtension, provided by Arma, with a stack trace.
pub type CallContextStackTrace = ArmaCallContext<WithStackTrace>;

#[derive(Clone, Default)]
/// Context of the Arma call.
pub struct ArmaCallContext<T: StackRequest> {
    pub(super) caller: Caller,
    pub(super) source: Source,
    pub(super) mission: Mission,
    pub(super) server: Server,
    pub(super) remote_exec_owner: i16,

    _stack_marker: std::marker::PhantomData<T>,
    stack: Option<ArmaContextStackTrace>,
}

impl<T: StackRequest> ArmaCallContext<T> {
    pub(crate) const fn new(
        caller: Caller,
        source: Source,
        mission: Mission,
        server: Server,
        remote_exec_owner: i16,
    ) -> Self {
        Self {
            caller,
            source,
            mission,
            server,
            remote_exec_owner,

            _stack_marker: std::marker::PhantomData,
            stack: None,
        }
    }

    /// Create a new ArmaCallContext from pointers provided by Arma.
    /// Used with Arma 2.18+, where `RV_CONTEXT_ARGUMENTS_VOID_PTR` passes the arguments as their own types.
    pub fn from_arma(args: *mut *mut i8, count: libc::c_int) -> Self {
        let raw = RawArmaCallContext::from_arma(args, count);
        Self {
            caller: Caller::from(raw.steam_id),
            source: Source::from(lossy_cstr(raw.source).as_str()),
            mission: Mission::from(lossy_cstr(raw.mission).as_str()),
            server: Server::from(lossy_cstr(raw.server).as_str()),
            remote_exec_owner: raw.remote_exec_owner,

            _stack_marker: std::marker::PhantomData,
            stack: raw.call_stack.map(ArmaContextStackTrace::from),
        }
    }

    /// Create a new ArmaCallContext from the string arguments provided by Arma prior to 2.18.
    pub(crate) fn from_arma_strings(args: *mut *mut i8, count: libc::c_int) -> Self {
        let count = usize::try_from(count).unwrap_or(0);
        let arg = |index: usize| {
            if index < count {
                lossy_cstr(unsafe { args.add(index).read_unaligned() })
            } else {
                String::new()
            }
        };
        Self {
            caller: Caller::from(arg(0).as_str()),
            source: Source::from(arg(1).as_str()),
            mission: Mission::from(arg(2).as_str()),
            server: Server::from(arg(3).as_str()),
            remote_exec_owner: arg(4).parse().unwrap_or_default(),

            _stack_marker: std::marker::PhantomData,
            stack: None,
        }
    }

    #[must_use]
    /// Player that called the extension. Can be [`Caller::Unknown`] when the player's steamID64 is unavailable
    /// # Note
    /// Unlike <https://community.bistudio.com/wiki/getPlayerUID> [`Caller::Steam`] isn't limited to multiplayer.
    pub const fn caller(&self) -> &Caller {
        &self.caller
    }

    #[must_use]
    /// Source from where the extension was called.
    pub const fn source(&self) -> &Source {
        &self.source
    }

    #[must_use]
    /// Current mission's name.
    /// # Note
    /// Can result in [`Mission::None`] in missions made prior to Arma v2.02.
    pub const fn mission(&self) -> &Mission {
        &self.mission
    }

    #[must_use]
    /// Current server's name
    pub const fn server(&self) -> &Server {
        &self.server
    }

    #[must_use]
    /// Remote execution owner.
    pub const fn remote_exec_owner(&self) -> i16 {
        self.remote_exec_owner
    }
}

impl ArmaCallContext<WithStackTrace> {
    #[must_use]
    /// Call stack of the extension call.
    /// Empty when Arma did not provide one (Arma < 2.18, debug builds, or testing).
    pub fn stack_trace(&self) -> &ArmaContextStackTrace {
        self.stack.as_ref().unwrap_or(&EMPTY_STACK)
    }

    /// Convert the context to one without a stack trace.
    pub(crate) fn into_without_stack(self) -> ArmaCallContext<WithoutStackTrace> {
        ArmaCallContext::new(
            self.caller,
            self.source,
            self.mission,
            self.server,
            self.remote_exec_owner,
        )
    }
}

/// Identification of the player calling your extension.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Caller {
    /// The player's steamID64.
    Steam(u64),
    #[default]
    /// Unable to determine.
    Unknown,
}

impl Caller {
    #[must_use]
    /// Convert the caller to a string.
    pub fn as_str(&self) -> String {
        match self {
            Self::Steam(id) => id.to_string(),
            Self::Unknown => "0".to_string(),
        }
    }

    #[must_use]
    /// Convert the caller to a u64.
    pub const fn as_u64(&self) -> u64 {
        match self {
            Self::Steam(id) => *id,
            Self::Unknown => 0,
        }
    }
}

impl From<&str> for Caller {
    fn from(s: &str) -> Self {
        if s.is_empty() || s == "0" {
            Self::Unknown
        } else {
            s.parse::<u64>().map_or(Self::Unknown, Self::Steam)
        }
    }
}

impl From<u64> for Caller {
    fn from(id: u64) -> Self {
        if id == 0 {
            Self::Unknown
        } else {
            Self::Steam(id)
        }
    }
}

/// Source of the extension call.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Source {
    /// Absolute path of the file on the players system.
    /// For example on windows: `C:\Users\user\Documents\Arma 3\missions\test.VR\fn_armaContext.sqf`.
    File(String),
    /// Path inside of a pbo.
    /// For example: `z\test\addons\main\fn_armaContext.sqf`.
    Pbo(String),
    #[default]
    /// Debug console or an other form of on the fly execution, such as mission triggers.
    Console,
}

impl Source {
    #[must_use]
    /// Convert the source to a string.
    pub fn as_str(&self) -> &str {
        match self {
            Self::File(s) | Self::Pbo(s) => s,
            Self::Console => "",
        }
    }
}

impl From<&str> for Source {
    fn from(s: &str) -> Self {
        if s.is_empty() {
            Self::Console
        } else if Path::new(s).is_absolute() {
            Self::File(s.to_string())
        } else {
            Self::Pbo(s.to_string())
        }
    }
}

impl From<*const libc::c_char> for Source {
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    fn from(s: *const libc::c_char) -> Self {
        Self::from(lossy_cstr(s).as_str())
    }
}

/// Current mission.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Mission {
    /// Mission name.
    Mission(String),
    #[default]
    /// Not in a mission.
    None,
}

impl Mission {
    /// Convert the mission to a string.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Mission(s) => s,
            Self::None => "",
        }
    }
}

impl From<&str> for Mission {
    fn from(s: &str) -> Self {
        if s.is_empty() {
            Self::None
        } else {
            Self::Mission(s.to_string())
        }
    }
}

impl From<*const libc::c_char> for Mission {
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    fn from(s: *const libc::c_char) -> Self {
        Self::from(lossy_cstr(s).as_str())
    }
}

/// Current server.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Server {
    /// Server name
    Multiplayer(String),
    #[default]
    /// Singleplayer or no mission
    Singleplayer,
}

impl Server {
    /// Convert the server to a string.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Multiplayer(s) => s,
            Self::Singleplayer => "",
        }
    }
}

impl From<&str> for Server {
    fn from(s: &str) -> Self {
        if s.is_empty() {
            Self::Singleplayer
        } else {
            Self::Multiplayer(s.to_string())
        }
    }
}

impl From<*const libc::c_char> for Server {
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    fn from(s: *const libc::c_char) -> Self {
        Self::from(lossy_cstr(s).as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caller_empty() {
        assert_eq!(Caller::from(""), Caller::Unknown);
    }

    #[test]
    fn caller_zero() {
        assert_eq!(Caller::from("0"), Caller::Unknown);
    }

    #[test]
    fn source_empty() {
        assert_eq!(Source::from(""), Source::Console);
    }

    #[test]
    fn source_pbo() {
        let path = "x\\ctx\\addons\\main\\fn_armaContext.sqf";
        assert_eq!(Source::from(path), Source::Pbo(path.to_string()));
    }

    #[test]
    fn source_file() {
        let path = env!("CARGO_MANIFEST_DIR");
        assert_eq!(Source::from(path), Source::File(path.to_string()));
    }

    #[test]
    fn mission_empty() {
        assert_eq!(Mission::from(""), Mission::None);
    }

    #[test]
    fn server_empty() {
        assert_eq!(Server::from(""), Server::Singleplayer);
    }

    #[test]
    fn lossy_invalid_utf8() {
        let bytes = b"mission\xff\0";
        let source = Source::from(bytes.as_ptr().cast::<libc::c_char>());
        assert_eq!(source, Source::Pbo("mission\u{fffd}".to_string()));
    }

    #[test]
    fn stack_trace_missing_is_empty() {
        let ctx = CallContextStackTrace::default();
        assert!(ctx.stack_trace().lines.is_empty());
    }

    #[test]
    fn from_arma_strings() {
        let values = [
            c"76561198000000000",
            c"z\\test\\addons\\main\\fn_test.sqf",
            c"mission",
            c"server",
            c"2",
        ];
        let mut args: Vec<*mut i8> = values.iter().map(|v| v.as_ptr().cast_mut()).collect();
        let ctx = CallContext::from_arma_strings(args.as_mut_ptr(), 5);
        assert_eq!(ctx.caller(), &Caller::Steam(76_561_198_000_000_000));
        assert_eq!(
            ctx.source(),
            &Source::Pbo("z\\test\\addons\\main\\fn_test.sqf".to_string())
        );
        assert_eq!(ctx.mission(), &Mission::Mission("mission".to_string()));
        assert_eq!(ctx.server(), &Server::Multiplayer("server".to_string()));
        assert_eq!(ctx.remote_exec_owner(), 2);

        let ctx = CallContext::from_arma_strings(args.as_mut_ptr(), 2);
        assert_eq!(ctx.mission(), &Mission::None);
        assert_eq!(ctx.remote_exec_owner(), 0);
    }
}
