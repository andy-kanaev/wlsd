use std::ffi::c_void;
use std::io;
use std::mem::MaybeUninit;
use std::os::windows::io::AsRawHandle;
use std::ptr;

type Handle = *mut c_void;

const ENABLE_PROCESSED_OUTPUT: u32 = 0x0001;
const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;

#[repr(C)]
struct Coord {
    x: i16,
    y: i16,
}

#[repr(C)]
struct Rect {
    left: i16,
    top: i16,
    right: i16,
    bottom: i16,
}

#[repr(C)]
struct ConsoleScreenBufferInfo {
    size: Coord,
    cursor: Coord,
    attributes: u16,
    window: Rect,
    maximum_window_size: Coord,
}

#[repr(C)]
struct FileTime {
    low: u32,
    high: u32,
}

#[repr(C)]
struct SystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetConsoleMode(handle: Handle, mode: *mut u32) -> i32;
    fn SetConsoleMode(handle: Handle, mode: u32) -> i32;
    fn GetConsoleScreenBufferInfo(handle: Handle, info: *mut ConsoleScreenBufferInfo) -> i32;
    fn FileTimeToSystemTime(file_time: *const FileTime, system_time: *mut SystemTime) -> i32;
    fn SystemTimeToTzSpecificLocalTimeEx(
        time_zone: *const c_void,
        utc: *const SystemTime,
        local: *mut SystemTime,
    ) -> i32;
}

pub struct AnsiMode<'a> {
    output: &'a io::Stdout,
    previous: Option<u32>,
}

impl<'a> AnsiMode<'a> {
    pub fn enable(output: &'a io::Stdout) -> Option<Self> {
        let handle = output.as_raw_handle();
        let mut mode = 0;
        // The borrowed stdout handle stays valid for the lifetime of the guard.
        if unsafe { GetConsoleMode(handle, &mut mode) } == 0 {
            return None;
        }
        let enabled = mode | ENABLE_PROCESSED_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING;
        let previous = if mode == enabled {
            None
        } else {
            if unsafe { SetConsoleMode(handle, enabled) } == 0 {
                return None;
            }
            Some(mode)
        };
        Some(Self { output, previous })
    }
}

impl Drop for AnsiMode<'_> {
    fn drop(&mut self) {
        if let Some(mode) = self.previous {
            unsafe { SetConsoleMode(self.output.as_raw_handle(), mode) };
        }
    }
}

pub fn console_width(output: &io::Stdout) -> Option<usize> {
    let mut info = MaybeUninit::<ConsoleScreenBufferInfo>::uninit();
    // On success the API initializes the supplied structure in full.
    if unsafe { GetConsoleScreenBufferInfo(output.as_raw_handle(), info.as_mut_ptr()) } == 0 {
        return None;
    }
    let window = unsafe { info.assume_init() }.window;
    (window.right >= window.left)
        .then(|| (i32::from(window.right) - i32::from(window.left) + 1) as usize)
}

pub fn local_modified_time(ticks: u64) -> Option<String> {
    let time = FileTime {
        low: ticks as u32,
        high: (ticks >> 32) as u32,
    };
    let mut utc = MaybeUninit::<SystemTime>::uninit();
    let mut local = MaybeUninit::<SystemTime>::uninit();
    // Both APIs initialize their output on success. A null zone selects the local zone.
    if unsafe { FileTimeToSystemTime(&time, utc.as_mut_ptr()) } == 0
        || unsafe {
            SystemTimeToTzSpecificLocalTimeEx(ptr::null(), utc.as_ptr(), local.as_mut_ptr())
        } == 0
    {
        return None;
    }
    let time = unsafe { local.assume_init() };
    Some(format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        time.year, time.month, time.day, time.hour, time.minute
    ))
}
