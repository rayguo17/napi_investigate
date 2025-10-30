
use std::{os::unix::thread, ptr::{null, null_mut}, sync::LazyLock};

use log::{error, info, set_logger};
use napi_derive_ohos::napi;
use napi_ohos::{Env, sys::{napi_async_work, napi_create_async_work, napi_create_threadsafe_function, napi_deferred, napi_env__, napi_get_named_property, napi_load_module, napi_threadsafe_function, napi_value}};

static LOGGER: LazyLock<hilog::Logger> = LazyLock::new(|| {
  let mut builder = hilog::Builder::new();
  
  builder
    .set_tag("avplayer_napi")
    .set_domain(hilog::LogDomain::new(0xE0C3))
    .filter_level(log::LevelFilter::Trace);
  builder.filter_module("", log::LevelFilter::Trace);
  builder.build()
});

pub struct CallbackData {
  pub tsfn: napi_threadsafe_function,
  pub work: napi_async_work,
  pub deferred: napi_deferred,
}

unsafe extern "C" fn call_js(env: *mut napi_env__, js_cb: napi_value, context: *mut core::ffi::c_void, data: *mut core::ffi::c_void) {
  // Implementation of the callback to be called from the native thread
  
}

#[napi]
pub fn add(env: Env,left: u32, right: u32) -> u32 {
  let _= set_logger(&*LOGGER);
  log::set_max_level(log::LevelFilter::Trace);
  let mut module_name: napi_value = std::ptr::null_mut();
  let module_path = "@kit.MediaKit\0".as_ptr() as *mut core::ffi::c_char;
  
  unsafe {napi_ohos::sys::napi_create_string_utf8(env.raw(), module_path, 3, &mut module_name)};
  let mut sys_module:napi_value = std::ptr::null_mut();
  unsafe {
    napi_load_module(env.raw(), module_path, &mut sys_module);
  }

  // Retrieve the 'createAVPlayer' method from the system library
  let utf8name = "createAVPlayer\0".as_ptr() as *mut core::ffi::c_char;
  let mut create_av_player_func:napi_value = std::ptr::null_mut();
  unsafe {
    napi_get_named_property(env.raw(), sys_module, utf8name, &mut create_av_player_func);
  }

  let mut resource_name:napi_value = std::ptr::null_mut();
  let res_str = "resourceName\0".as_ptr() as *mut core::ffi::c_char;
  unsafe {
    napi_ohos::sys::napi_create_string_utf8(env.raw(), res_str, 12, &mut resource_name);
  }
  let mut callback_data = CallbackData {
    tsfn: std::ptr::null_mut(),
    work: std::ptr::null_mut(),
    deferred: std::ptr::null_mut(),
  };
  let thread_finalize_data = Box::into_raw(Box::new(callback_data)) as *mut core::ffi::c_void;
  unsafe {
    napi_create_threadsafe_function(env.raw(), create_av_player_func, null_mut(), resource_name, 0, 1, thread_finalize_data, None, thread_finalize_data, Some(call_js), &mut (*(thread_finalize_data as *mut CallbackData)).tsfn);
  };
  unsafe {
    napi_create_async_work(env.raw(), std::ptr::null(), resource_name, 0, complete, data, result);
  }

  let mut result:napi_value = std::ptr::null_mut();
  unsafe {
    napi_ohos::sys::napi_call_function(env.raw(), sys_module, create_av_player_func, 0, std::ptr::null(), &mut result);
  }
  let mut width_value:napi_value = std::ptr::null_mut();
  let width_str = "width\0".as_ptr() as *mut core::ffi::c_char;
  unsafe {
    napi_get_named_property(env.raw(), result, width_str, &mut width_value);
  }
  let mut width:f64 = 0.0;
  unsafe {
    napi_ohos::sys::napi_get_value_double(env.raw(), width_value, &mut width);
  }
  
  
  error!("Display width: {}", width);
  left + right
}