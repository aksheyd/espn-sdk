use espn_sdk_core::Error;
use pyo3::create_exception;
use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;

create_exception!(espn_sdk, EspnError, PyRuntimeError);
create_exception!(espn_sdk, AuthError, EspnError);
create_exception!(espn_sdk, LeagueNotVisibleError, AuthError);
create_exception!(espn_sdk, ForbiddenError, EspnError);
create_exception!(espn_sdk, NotFoundError, EspnError);
create_exception!(espn_sdk, RateLimitError, EspnError);
create_exception!(espn_sdk, NetworkError, EspnError);
create_exception!(espn_sdk, DecodeError, EspnError);
create_exception!(espn_sdk, InputError, EspnError);

pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.add("EspnError", py.get_type::<EspnError>())?;
    m.add("AuthError", py.get_type::<AuthError>())?;
    m.add(
        "LeagueNotVisibleError",
        py.get_type::<LeagueNotVisibleError>(),
    )?;
    m.add("ForbiddenError", py.get_type::<ForbiddenError>())?;
    m.add("NotFoundError", py.get_type::<NotFoundError>())?;
    m.add("RateLimitError", py.get_type::<RateLimitError>())?;
    m.add("NetworkError", py.get_type::<NetworkError>())?;
    m.add("DecodeError", py.get_type::<DecodeError>())?;
    m.add("InputError", py.get_type::<InputError>())
}

pub(crate) fn py_err(err: Error) -> PyErr {
    let message = err.to_string();
    let raised = match &err {
        Error::Unauthorized { .. } => AuthError::new_err(message),
        Error::LeagueNotVisible => LeagueNotVisibleError::new_err(message),
        Error::Forbidden => ForbiddenError::new_err(message),
        Error::NotFound | Error::PlayerNotFound => NotFoundError::new_err(message),
        Error::RateLimited { .. } => RateLimitError::new_err(message),
        Error::Timeout | Error::Connect | Error::Request => NetworkError::new_err(message),
        Error::Decode(_) => DecodeError::new_err(message),
        Error::InvalidCookies
        | Error::InvalidProxy
        | Error::InvalidDateWindow
        | Error::InvalidWeekRange
        | Error::InvalidTransactionType
        | Error::InvalidPlayerFilter
        | Error::InvalidScoring
        | Error::MissingLeagueId => InputError::new_err(message),
        _ => EspnError::new_err(message),
    };
    Python::attach(|py| match describe(raised.value(py), &err) {
        Ok(()) => raised,
        Err(failed) => failed,
    })
}

fn describe(value: &Bound<'_, pyo3::exceptions::PyBaseException>, err: &Error) -> PyResult<()> {
    let retry_after = match err {
        Error::RateLimited { retry_after } => retry_after.map(|wait| wait.as_secs_f64()),
        _ => None,
    };
    let field = match err {
        Error::Decode(e) => e.field(),
        _ => None,
    };
    value.setattr("code", err.code())?;
    value.setattr("status", err.status())?;
    value.setattr("retry_after", retry_after)?;
    value.setattr("field", field)
}
