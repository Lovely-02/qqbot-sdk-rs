use napi::{
    Env, Error, JsValue, Result, Unknown,
    bindgen_prelude::{FromNapiValue, Function, JsObjectValue, Object, Uint8ArraySlice},
    check_status, sys,
};
use std::ptr;

fn has_private_backing(env: &Env, view: Unknown<'_>) -> Result<bool> {
    let mut kind = 0;
    let mut backing = ptr::null_mut();
    // SAFETY: 两个句柄来自同一次 N-API 调用。这里只查询视图类型和底层对象。
    check_status!(
        unsafe {
            sys::napi_get_typedarray_info(
                env.raw(),
                view.raw(),
                &mut kind,
                ptr::null_mut(),
                ptr::null_mut(),
                &mut backing,
                ptr::null_mut(),
            )
        },
        "Expected an upload Buffer"
    )?;
    if kind != sys::TypedarrayType::uint8_array {
        return Err(Error::from_reason("Expected an upload Buffer"));
    }
    Object::from_raw(env.raw(), backing).is_arraybuffer()
}

pub(super) fn snapshot(env: &Env, data: Unknown<'_>) -> Result<Vec<u8>> {
    let private = if has_private_backing(env, data)? {
        data
    } else {
        // 共享内存可能由其他线程写入，交给 JS 引擎复制当前视图。
        let constructor: Function = env.get_global()?.get_named_property("Uint8Array")?;
        let copy = constructor.new_instance(data)?;
        if !has_private_backing(env, copy)? {
            return Err(Error::from_reason("Expected an unshared upload snapshot"));
        }
        copy
    };
    // 在当前 JS 线程直接复制普通视图，随后读取其他参数时才会触发 getter。
    Ok(Uint8ArraySlice::from_unknown(private)?.to_vec())
}
