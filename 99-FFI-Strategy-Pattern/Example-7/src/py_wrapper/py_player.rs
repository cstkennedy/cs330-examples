use pyo3::exceptions::PyValueError;
use pyo3::inspect::PyStaticExpr;
use pyo3::prelude::*;
use pyo3::type_hint_identifier;

use crate::error::StrategyCreationError;
use crate::mono_strategy::MonoStrategy;
use crate::player::Player;
use crate::py_wrapper::py_strategy::*;
use crate::py_wrapper::traits::{DunderRepr, PyWrapped, PyWrapper};
use crate::strategy::{PredefinedMoves, Strategy};

impl PyWrapped for Option<Player> {
    type Language = super::traits::language::RustForPython;
    type WrappedBy = PyPlayer;
}

impl DunderRepr for Player {
    type Error = PyErr;

    fn repr_helper(&self) -> Result<String, Self::Error> {
        let repr_str = match (self.is_human(), self.get_strategy()) {
            (true, _) => format!("Player.create_human(name=\"{}\")", self.get_name()),
            (false, MonoStrategy::PredefinedMoves { .. }) => {
                format!("Player.create_computer(name=\"{}\",...)", self.get_name())
            }
            (false, MonoStrategy::PyStrategy { wrapped }) => {
                format!(
                    "Player.create_custom_computer(name=\"{}\", strategy={})",
                    self.get_name(),
                    wrapped.repr_helper()?
                )
            }
            (false, MonoStrategy::Keyboard { .. }) => todo!(),
        };

        Ok(repr_str)
    }
}

impl<'a, 'py> FromPyObject<'a, 'py> for Player {
    type Error = PyErr;

    const INPUT_TYPE: PyStaticExpr = type_hint_identifier!("tictactoe", "Player");

    fn extract(obj: Borrowed<'a, 'py, PyAny>) -> Result<Self, Self::Error> {
        let mut py_player: PyRefMut<'_, PyPlayer> = obj.extract()?;

        match py_player.player.take() {
            None => Err(PyValueError::new_err("Player has already been exhausted")),
            Some(player) => Ok(player),
        }
    }
}

impl<'py> IntoPyObject<'py> for Player {
    type Target = PyPlayer;
    type Output = Bound<'py, Self::Target>;
    type Error = PyErr;

    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        let py_player = PyPlayer::from(self);

        Bound::new(py, py_player)
    }
}

#[pyclass(name = "Player")]
pub struct PyPlayer {
    pub(crate) player: Option<Player>,
}

impl From<Player> for PyPlayer {
    fn from(player: Player) -> PyPlayer {
        PyPlayer {
            player: Some(player),
        }
    }
}

impl PyWrapper for PyPlayer {
    type WrappedType = Option<Player>;

    fn get_wrapped(&self) -> &Self::WrappedType {
        &self.player
    }
}

impl PyPlayer {
    #[rustfmt::skip]
    fn impl_create_computer<S>(name: &str, strategy: S) -> PyPlayer
    where
        S: Strategy + Into<MonoStrategy>,
    {
        Player::builder()
            .with_name(name)
            .with_strategy(strategy)
            .build()
            .into()
    }
}

#[pymethods]
impl PyPlayer {
    #[rustfmt::skip]
    #[staticmethod]
    pub fn create_human(name: &str) -> Self {
        Player::builder()
            .human()
            .with_name(name)
            .build()
            .into()
    }

    #[staticmethod]
    pub fn create_computer(name: &str, moves: Vec<usize>) -> Result<Self, StrategyCreationError> {
        Ok(Self::impl_create_computer(
            name,
            PredefinedMoves::from_iterable_nondiscarding(moves)?,
        ))
    }

    #[staticmethod]
    pub fn create_custom_computer(name: &str, strategy: PyStrategy) -> Self {
        Self::impl_create_computer(name, strategy)
    }

    #[getter]
    pub fn get_name(&self) -> PyResult<String> {
        match &self.player {
            Some(player) => Ok(player.get_name().to_owned()),
            None => todo!(),
        }
    }

    pub fn __repr__(&self) -> PyResult<String> {
        self.repr_helper()
    }
}
