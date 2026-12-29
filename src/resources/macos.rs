use super::ticks::Ticks;
use std::ptr;

#[repr(C)]
struct Timebase {
    numer: u32,
    denom: u32,
}

unsafe extern "C" {
    fn mach_continuous_time() -> u64;
    fn mach_timebase_info(info: *mut Timebase) -> i32;
    fn mach_host_self() -> libc::mach_port_t;
    static mach_task_self_: libc::mach_port_t;
    fn mach_port_deallocate(task: libc::mach_port_t, name: libc::mach_port_t) -> i32;
}

pub(super) fn boot_id() -> Option<String> {
    let mut bytes = [0u8; 37];
    let mut len = bytes.len();
    // SAFETY: the name is NUL terminated and len bounds the writable output.
    let result = unsafe {
        libc::sysctlbyname(
            c"kern.bootsessionuuid".as_ptr(),
            bytes.as_mut_ptr().cast(),
            &mut len,
            ptr::null_mut(),
            0,
        )
    };
    if result != 0 || len != bytes.len() || bytes[36] != 0 {
        return None;
    }
    std::str::from_utf8(&bytes[..36]).ok().map(str::to_owned)
}

pub(super) fn millis() -> Option<i64> {
    let mut scale = Timebase { numer: 0, denom: 0 };
    // SAFETY: Timebase matches mach_timebase_info_data_t in mach_time.h.
    if unsafe { mach_timebase_info(&mut scale) } != 0 || scale.numer == 0 {
        return None;
    }
    // SAFETY: this clock takes no pointers and includes time asleep.
    let ticks = unsafe { mach_continuous_time() };
    let nanos = u128::from(ticks) * u128::from(scale.numer);
    i64::try_from(nanos.checked_div(u128::from(scale.denom))? / 1_000_000).ok()
}

pub(super) fn ticks() -> Option<Ticks> {
    let mut data = ptr::null_mut();
    let mut cores = 0;
    let mut count = 0;
    // SAFETY: Mach initializes the out parameters on success. Balance the
    // host right on both paths. Aggregate host_statistics can return cached data.
    let result = unsafe {
        let host = mach_host_self();
        let result = libc::host_processor_info(
            host,
            libc::PROCESSOR_CPU_LOAD_INFO,
            &mut cores,
            &mut data,
            &mut count,
        );
        mach_port_deallocate(mach_task_self_, host);
        result
    };
    if result != libc::KERN_SUCCESS || data.is_null() {
        return None;
    }
    // SAFETY: Mach returns count integer words in one VM allocation. Only
    // owned totals escape this block. Both supported Mac targets are 64-bit.
    unsafe {
        let words = std::slice::from_raw_parts(data.cast::<u32>(), count as usize);
        let totals = Ticks::macos(cores, words);
        libc::vm_deallocate(mach_task_self_, data as usize, std::mem::size_of_val(words));
        totals
    }
}

pub(super) fn process_identity(pid: i32) -> Option<(i32, i64)> {
    let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::uninit();
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as i32;
    // SAFETY: the buffer matches the requested record. A partial write
    // cannot establish identity and is never read.
    let count = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTBSDINFO,
            0,
            info.as_mut_ptr().cast(),
            size,
        )
    };
    if count != size {
        return None;
    }
    // SAFETY: proc_pidinfo returned the full record.
    let info = unsafe { info.assume_init() };
    if info.pbi_pid != pid as u32 || info.pbi_start_tvusec >= 1_000_000 {
        return None;
    }
    let started = start_micros(info.pbi_start_tvsec, info.pbi_start_tvusec)?;
    Some((info.pbi_pgid.try_into().ok()?, started))
}

fn start_micros(seconds: u64, fraction: u64) -> Option<i64> {
    let micros = seconds.checked_mul(1_000_000)?.checked_add(fraction)?;
    micros.try_into().ok()
}
