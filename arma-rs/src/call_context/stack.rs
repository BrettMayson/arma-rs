use std::ffi::CStr;

#[repr(C)]
#[doc(hidden)]
/// Stack Trace data from Arma, pub for emulation testing.
pub struct RawStackTraceLine {
    // Line number in file (before preprocessing if preprocessed with line numbers)
    pub line_number: u32,
    // File offset in bytes from the start of the file (after preprocessing)
    pub file_offset: u32,
    // Filepath to the source file
    pub source_file: *const libc::c_char,
    // scopeName set on that level
    pub scope_name: *const libc::c_char,
    // Complete fileContent of the sourceFile (after preprocessing, can be combined with fileOffset to find exact location)
    pub file_content: *const libc::c_char,
}

#[repr(C)]
#[doc(hidden)]
/// Stack Trace data from Arma, pub for emulation testing.
pub struct RawContextStackTrace {
    pub lines: *mut RawStackTraceLine,
    pub line_count: u32,
}

impl RawContextStackTrace {
    pub fn to_lines(&self) -> Option<Vec<RawStackTraceLine>> {
        if self.line_count == 0 || self.lines.is_null() {
            return None;
        }

        let mut lines = Vec::with_capacity(self.line_count as usize);
        for i in 0..self.line_count as usize {
            lines.push(unsafe { self.lines.add(i).read_unaligned() });
        }
        Some(lines)
    }
}

fn lossy_cstr(ptr: *const libc::c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}

#[derive(Debug, Clone)]
pub struct ArmaContextStackTrace {
    pub lines: Vec<ArmaStackTraceLine>,
}

#[derive(Debug, Clone)]
pub struct ArmaStackTraceLine {
    pub line_number: u32,
    pub file_offset: u32,
    pub source_file: String,
    pub scope_name: String,
    pub file_content: String,
}

impl From<*const RawContextStackTrace> for ArmaContextStackTrace {
    fn from(raw: *const RawContextStackTrace) -> Self {
        unsafe {
            let Some(raw) = raw.as_ref() else {
                return Self { lines: Vec::new() };
            };
            let lines = raw
                .to_lines()
                .unwrap_or_default()
                .iter()
                .map(|line| ArmaStackTraceLine {
                    line_number: line.line_number,
                    file_offset: line.file_offset,
                    source_file: lossy_cstr(line.source_file),
                    scope_name: lossy_cstr(line.scope_name),
                    file_content: lossy_cstr(line.file_content),
                })
                .collect();
            Self { lines }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_stack() {
        let stack = ArmaContextStackTrace::from(std::ptr::null::<RawContextStackTrace>());
        assert!(stack.lines.is_empty());
    }

    #[test]
    fn empty_stack() {
        let raw = RawContextStackTrace {
            lines: std::ptr::null_mut(),
            line_count: 0,
        };
        let stack = ArmaContextStackTrace::from(&raw as *const RawContextStackTrace);
        assert!(stack.lines.is_empty());
    }
}
