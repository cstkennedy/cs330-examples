use pyo3::prelude::*;
use pyo3::type_hint_identifier;

use crate::game::{CompletedGame, Game};
use crate::player::Player;
use crate::py_wrapper::py_player::*;
use crate::py_wrapper::traits::{self, DunderRepr, PyWrapped};

#[pyclass(name = "Game")]
pub struct PyGame {
    game: Option<Game<Player, Player>>,
}

impl From<Game<Player, Player>> for PyGame {
    fn from(game: Game<Player, Player>) -> Self {
        PyGame { game: Some(game) }
    }
}

#[pymethods]
impl PyGame {
    #[rustfmt::skip]
    #[new]
    pub fn new_with_players(player1: Player, player2: Player) -> PyGame {
        let game = Game::new()
            .add_player(player1)
            .add_player(player2)
            .into();

        game
    }

    pub fn play_match(&mut self) -> PyResult<PyCompletedGame> {
        let completed_game = self
            .game
            .take()
            .ok_or_else(|| {
                pyo3::exceptions::PyValueError::new_err("Game has already been exhausted")
            })?
            .play_match();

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

impl TryFrom<CompletedGame> for PyCompletedGame {
    type Error = PyErr;

    fn try_from(game: CompletedGame) -> Result<Self, Self::Error> {
        Python::attach(|py| match game {
            CompletedGame::Win { winner, loser } => Ok(Self::Win {
                winner: winner.into_pyobject(py)?.unbind(),
                loser: loser.into_pyobject(py)?.unbind(),
            }),
            CompletedGame::Forfeit { winner, loser } => Ok(Self::Forfeit {
                winner: winner.into_pyobject(py)?.unbind(),
                loser: loser.into_pyobject(py)?.unbind(),
            }),
            CompletedGame::Stalemate { player_1, player_2 } => Ok(Self::Stalemate {
                player_1: player_1.into_pyobject(py)?.unbind(),
                player_2: player_2.into_pyobject(py)?.unbind(),
            }),
        })
    }
}

#[pyclass(name = "CompletedGame")]
pub enum PyCompletedGame {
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
impl PyCompletedGame {
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        match *self {
            Self::Win {
                ref winner,
                ref loser,
            } => Ok(format!(
                "CompletedGame.Win(\n  winner={},\n  loser={}\n)",
                winner.borrow(py).__repr__()?,
                loser.borrow(py).__repr__()?
            )),
            Self::Stalemate {
                ref player_1,
                ref player_2,
            } => Ok(format!(
                "CompletedGame.Stalemate(\n  player_1={},\n  player_2={}\n)",
                player_1.borrow(py).__repr__()?,
                player_2.borrow(py).__repr__()?
            )),
            Self::Forfeit {
                ref winner,
                ref loser,
            } => Ok(format!(
                "CompletedGame.Forfeit(\n  winner={},\n  loser={}\n)",
                winner.borrow(py).__repr__()?,
                loser.borrow(py).__repr__()?
            )),
        }
    }

    fn __str__(&self, py: Python<'_>) -> PyResult<String> {
        match *self {
            Self::Win { ref winner, .. } => Ok(format!(
                "Congratulations {}!!",
                winner.borrow(py).get_name()?
            )),
            Self::Stalemate { .. } => Ok(format!("Stalemate...")),
            Self::Forfeit {
                winner: _, // ignore
                ref loser,
            } => Ok(format!("{} forfeited.", loser.borrow(py).get_name()?)),
        }
    }
}
