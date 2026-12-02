mod bot;
mod bridge;
mod gateway;
mod target;

use pyo3::prelude::*;

use crate::bot::PythonBot;
use crate::bridge::{ApiError, BotError};
use crate::target::{PythonTarget, PythonUser};

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PythonBot>()?;
    module.add_class::<PythonTarget>()?;
    module.add_class::<PythonUser>()?;
    module.add("BotError", module.py().get_type::<BotError>())?;
    module.add("ApiError", module.py().get_type::<ApiError>())?;
    Ok(())
}
