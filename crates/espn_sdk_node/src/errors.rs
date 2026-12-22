use espn_sdk_core::Error as Core;
use napi::bindgen_prelude::*;

/// Outcome of a read. Rejecting from here, where an `Env` exists, lets the
/// JavaScript error carry `code`, `status`, `retryAfter`, and `field`.
pub struct Read<T>(pub(crate) std::result::Result<T, Core>);

impl<T: TypeName> TypeName for Read<T> {
    fn type_name() -> &'static str {
        T::type_name()
    }

    fn value_type() -> ValueType {
        T::value_type()
    }
}

impl<T: ToNapiValue> ToNapiValue for Read<T> {
    unsafe fn to_napi_value(env: sys::napi_env, read: Self) -> Result<sys::napi_value> {
        match read.0 {
            Ok(value) => unsafe { T::to_napi_value(env, value) },
            Err(err) => Err(rejection(&Env::from_raw(env), &err)?),
        }
    }
}

fn rejection(env: &Env, err: &Core) -> Result<Error> {
    let retry_after = match err {
        Core::RateLimited { retry_after } => retry_after.map(|wait| wait.as_secs_f64()),
        _ => None,
    };
    let field = match err {
        Core::Decode(e) => e.field(),
        _ => None,
    };
    let mut object = env.create_error(Error::from_reason(err.to_string()))?;
    object.set_named_property("code", err.code())?;
    object.set_named_property("status", err.status())?;
    object.set_named_property("retryAfter", retry_after)?;
    object.set_named_property("field", field)?;
    Ok(Error::from(object.to_unknown()))
}

/// A failure thrown before any request. It carries `code` only.
pub(crate) type Code = &'static str;

pub(crate) fn input_err(err: Core) -> Error<Code> {
    Error::new(err.code(), err.to_string())
}
