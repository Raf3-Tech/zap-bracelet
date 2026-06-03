// VaListImpl was removed from core::ffi in newer nightly; since wifi-logs is
// not enabled in this build the function body is empty.
#[allow(unused)]
pub unsafe extern "C" fn syslog(
    _priority: u32,
    _format: *const u8,
    _args: *mut core::ffi::c_void,
) {
    #[cfg(feature = "wifi-logs")]
    {
        let res_str = crate::compat::common::str_from_c(_format);
        log::info!("{}", res_str);
    }
}
