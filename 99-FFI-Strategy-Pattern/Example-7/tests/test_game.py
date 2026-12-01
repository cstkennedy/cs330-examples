import pytest
from hamcrest import (
    assert_that,
    contains_exactly,
    equal_to,
    has_length,
    is_,
    instance_of,
)

from tictactoe import CompletedGame, Game, Player


def test_out_of_moves_player_1() -> None:
    moves_for_tom: list[int] = [5, 1]
    moves_for_jay: list[int] = [5, 1, 3, 7, 9, 2, 4, 6, 8]

    game = Game(
        player1=Player.create_computer(name="Thomas", moves=moves_for_tom),
        player2=Player.create_computer(name="Jay", moves=moves_for_jay),
    ).play_match()

    assert_that(game, is_(instance_of(CompletedGame.Forfeit)))

    assert_that(game.winner.name, is_(equal_to("Jay")))
    assert_that(game.loser.name, is_(equal_to("Thomas")))


def test_out_of_moves_player_2() -> None:
    game = Game(
        player1=Player.create_computer(
            name="Thomas", moves=[5, 1, 3, 7, 9, 2, 4, 6, 8]
        ),
        player2=Player.create_computer(name="Jay", moves=[5, 1]),
    ).play_match()

    assert_that(game, is_(instance_of(CompletedGame.Forfeit)))

    assert_that(game.winner.name, is_(equal_to("Thomas")))
    assert_that(game.loser.name, is_(equal_to("Jay")))


def test_stalemate() -> None:
    game = Game(
        player1=Player.create_computer(
            name="Thomas", moves=[5, 1, 3, 7, 9, 2, 4, 6, 8]
        ),
        player2=Player.create_computer(
            name="Jay", moves=[5, 1, 3, 7, 9, 2, 4, 6, 8]
        ),
    ).play_match()

    assert_that(game, is_(instance_of(CompletedGame.Stalemate)))

    assert_that(game.player_1.name, is_(equal_to("Thomas")))
    assert_that(game.player_2.name, is_(equal_to("Jay")))


def test_win_player_1() -> None:
    game = Game(
        player1=Player.create_computer(name="Thomas", moves=[5, 1, 9]),
        player2=Player.create_computer(
            name="Jay", moves=[5, 3, 7, 9, 2, 4, 6, 8]
        ),
    ).play_match()

    assert_that(game, is_(instance_of(CompletedGame.Win)))

    assert_that(game.winner.name, is_(equal_to("Thomas")))
    assert_that(game.loser.name, is_(equal_to("Jay")))


def test_win_player_2() -> None:
    game = Game(
        player1=Player.create_computer(name="Thomas", moves=[5, 1, 2, 4]),
        player2=Player.create_computer(name="Jay", moves=[3, 6, 9]),
    ).play_match()

    assert_that(game, is_(instance_of(CompletedGame.Win)))

    assert_that(game.winner.name, is_(equal_to("Jay")))
    assert_that(game.loser.name, is_(equal_to("Thomas")))


def test_exhausted_player_1() -> None:
    tom = Player.create_computer(name="Thomas", moves=[5, 1, 9])
    jay = Player.create_computer(name="Jay", moves=[5, 3, 7, 9, 2, 4, 6, 8])
    ivan = Player.create_computer(name="Ivan", moves=[5, 3, 7, 9, 2, 4, 6, 8])

    _ = Game(player1=tom, player2=jay)

    with pytest.raises(ValueError):
        _ = Game(player1=tom, player2=ivan)


def test_exhausted_player_2() -> None:
    tom = Player.create_computer(name="Thomas", moves=[5, 1, 9])
    jay = Player.create_computer(name="Jay", moves=[5, 3, 7, 9, 2, 4, 6, 8])
    ivan = Player.create_computer(name="Ivan", moves=[5, 3, 7, 9, 2, 4, 6, 8])

    _ = Game(player1=tom, player2=jay)

    with pytest.raises(ValueError):
        _ = Game(player1=ivan, player2=jay)


def test_exhausted_players() -> None:
    tom = Player.create_computer(name="Thomas", moves=[5, 1, 9])
    jay = Player.create_computer(name="Jay", moves=[5, 3, 7, 9, 2, 4, 6, 8])

    _ = Game(player1=tom, player2=jay)

    with pytest.raises(ValueError):
        _ = Game(player1=tom, player2=jay)


def test_game_already_played() -> None:
    game = Game(
        player1=Player.create_computer(name="Thomas", moves=[5, 1, 2, 4]),
        player2=Player.create_computer(name="Jay", moves=[3, 6, 9]),
    )

    _ = game.play_match()

    with pytest.raises(ValueError):
        _ = game.play_match()
