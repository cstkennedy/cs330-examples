use pyo3::inspect::PyStaticExpr;
use pyo3::prelude::*;
use pyo3::type_hint_identifier;

use crate::game::{CompletedGame, Game};
use crate::player::Player;
use crate::py_wrapper::py_player::*;
use crate::py_wrapper::traits::{self, DunderRepr, PyWrapped, PyWrapper};
use crate::strategy::*;

#[pyclass(name = "Game")]
pub struct PyGame {
    game: Option<Game<Player, Player>>,
}

impl From<Game<Player, Player>> for PyGame {
    fn from(game: Game<Player, Player>) -> Self {
        PyGame { game: Some(game) }
    }
}

impl<'a, 'py> FromPyObject<'a, 'py> for Player {
    type Error = PyErr;

    const INPUT_TYPE: PyStaticExpr = type_hint_identifier!("tictactoe", "Player");

    fn extract(obj: Borrowed<'a, 'py, PyAny>) -> Result<Self, Self::Error> {
        let mut py_player: PyRefMut<'_, PyPlayer> = obj.extract()?;

        match py_player.player.take() {
            None => Err(pyo3::exceptions::PyValueError::new_err(
                "Player has already been exhausted",
            )),
            Some(player) => Ok(player),
        }
    }
}

#[pymethods]
impl PyGame {
    /*
    #[rustfmt::skip]
    #[new]
    pub fn new_with_players(player1: &mut PyPlayer, player2: &mut PyPlayer) -> PyResult<PyGame> {
        let game = Game::new()
            .add_player(player1.player.take().unwrap())
            .add_player(player2.player.take().unwrap())
            .into();

        Ok(game)
    }
    */
    #[rustfmt::skip]
    #[new]
    pub fn new_with_players(player1: Player, player2: Player) -> PyGame {
        let game = Game::new()
            .add_player(player1)
            .add_player(player2)
            .into();

        game
    }

    pub fn play_match(&mut self) -> PyResult<ReplacementPyCompletedGame> {
        let game = self.game.take().unwrap();
        let completed_game = game.play_match();

        // Ok(completed_game.into())
        completed_game.try_into()
    }

    pub fn __repr__(&self) -> PyResult<String> {
        todo!()
    }
}

impl PyWrapped for Game<Player, Player> {
    type Language = traits::language::RustForPython;
    type WrappedBy = PyGame;
}

impl DunderRepr for Game<Player, Player> {
    type Error = PyErr;

    fn repr_helper(&self) -> Result<String, Self::Error> {
        todo!()
    }
}

#[pyclass(name = "CompletedGame")]
pub struct PyCompletedGame {
    game: CompletedGame,
}

impl From<CompletedGame> for PyCompletedGame {
    fn from(game: CompletedGame) -> Self {
        PyCompletedGame { game }
    }
}

impl PyWrapper for PyCompletedGame {
    type WrappedType = CompletedGame;

    fn get_wrapped(&self) -> &Self::WrappedType {
        &self.game
    }
}

impl PyWrapped for CompletedGame {
    type Language = traits::language::RustForPython;
    type WrappedBy = PyCompletedGame;
}

impl DunderRepr for CompletedGame {
    type Error = PyErr;

    fn repr_helper(&self) -> Result<String, Self::Error> {
        match self {
            CompletedGame::Win { winner, loser } => Ok(format!(
                "CompletedGame::Win(\n  winner={},\n  loser={}\n)",
                winner.repr_helper()?,
                loser.repr_helper()?
            )),
            _ => Ok("...".to_owned()),
        }
    }
}

#[pymethods]
impl PyCompletedGame {
    pub fn __repr__(&self) -> PyResult<String> {
        self.repr_helper()
    }

    pub fn __str__(&self) -> String {
        self.game.to_string()
    }
}

/*
impl TryFrom<Player> for Py<PyPlayer> {
    type Error = PyErr;

    fn try_from(player: Player) -> Result<Self, Self::Error> {
        let py_player = PyPlayer::from(player);

        Py::new(py, py_player)
    }
}
*/

// Thank you Gemini (convert TryFrom to IntoPyObject)
impl<'py> IntoPyObject<'py> for Player {
    type Target = PyPlayer;
    type Output = Bound<'py, Self::Target>;
    type Error = PyErr;

    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        let py_player = PyPlayer::from(self);

        Bound::new(py, py_player)
    }
}

impl TryFrom<CompletedGame> for ReplacementPyCompletedGame {
    type Error = PyErr;

    fn try_from(game: CompletedGame) -> Result<Self, Self::Error> {
        Python::attach(|py| match game {
            CompletedGame::Win { winner, loser } => Ok(Self::Win {
                winner: winner.into_pyobject(py)?.unbind(),
                loser: loser.into_pyobject(py)?.unbind(),
            }),
            _ => todo!(),
        })
    }
}

#[pyclass]
pub enum ReplacementPyCompletedGame {
    Win {
        winner: Py<PyPlayer>,
        loser: Py<PyPlayer>,
    },
    Stalemate {
        player_1: Py<PyPlayer>,
        player_2: Py<PyPlayer>,
    },
    Forfeit {
        winner: Py<PyPlayer>,
        loser: Py<PyPlayer>,
    },
}

#[pymethods]
impl ReplacementPyCompletedGame {
    // Thank you Gemini for "py: Python<'_>" and ".borrow"
    fn __str__(&self, py: Python<'_>) -> PyResult<String> {
        match *self {
            Self::Win { ref winner, .. } => {
                Ok(format!("Congratulations {}!!", winner.borrow(py).get_name()?))
            }
            Self::Stalemate { .. } => {
                Ok(format!("Stalemate..."))
            }
            Self::Forfeit {
                winner: _, // ignore
                ref loser,
            } => {
                Ok(format!("{} forfeited.", loser.borrow(py).get_name()?))
            }
        }
    }
}
