use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const LIMIT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentDrawLimit(1)],
    }],
    ..CardRules::EMPTY
};
const EMPTY_WIN: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::WinInsteadOfEmptyLibraryDraw],
    }],
    ..CardRules::EMPTY
};
const DOUBLE: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::DoubleDraw],
    }],
    effect: Effect::Creature(2, 2),
    ..CardRules::EMPTY
};
const WIN_RESTRICTION: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantLoseGameAndOpponentsCantWin],
    }],
    effect: Effect::Creature(2, 2),
    ..CardRules::EMPTY
};
const DRAW_THREE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 3)],
    ),
    ..CardRules::EMPTY
};
const DRAW_AND_GAIN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn clear_library(game: &mut Game, player: Player) {
    for id in game.state.players[player.index()].library.clone() {
        game.move_object(id, Zone::Exile);
    }
}

fn drawn(game: &Game, player: Player) -> u64 {
    game.state.players[player.index()].cards_drawn_this_turn
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn opposing_draw_cap_counts_only_actual_draws_and_retains_unused_replacements() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &LIMIT),
        (named("Quick Study"), &DRAW_THREE),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let limiter = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let draw_spell = put(&mut game, player, "Quick Study", Zone::Hand);
        let untouched = put(&mut game, player, "Shock", Zone::Library);
        let hidden = put(&mut game, player, "Island", Zone::Library);
        let publicly_exiled = put(&mut game, player, "Plains", Zone::Library);
        game.replace_next_draw_with_top_exile_play(player, game.object_ref(limiter));

        cast(&mut game, draw_spell, None);
        settle(&mut game);
        assert_eq!(drawn(&game, player), 1);
        assert_eq!(game.object_view(publicly_exiled).zone, Zone::Exile);
        assert_eq!(game.object_view(hidden).zone, Zone::Hand);
        assert_eq!(game.top_library_card(player), Some(untouched));
        assert!(
            !game
                .observe(player.other())
                .objects
                .iter()
                .any(|o| o.id == hidden),
        );

        game.replace_next_draw_with_top_exile_play(player, game.object_ref(limiter));
        game.draw_many_interruptible(player, 1);
        assert_eq!(drawn(&game, player), 1);
        assert_eq!(game.top_library_card(player), Some(untouched));
        game.draw_many_interruptible(player.other(), 2);
        assert_eq!(drawn(&game, player.other()), 2);

        game.move_object(limiter, Zone::Graveyard);
        game.draw_many_interruptible(player, 1);
        assert_eq!(game.object_view(untouched).zone, Zone::Exile);
        assert_eq!(drawn(&game, player), 1);
        game.draw_many_interruptible(player, 1);
        assert_eq!(drawn(&game, player), 2);
    }
}

#[test]
fn opposing_draw_cap_applies_after_each_doubled_child_and_resets_each_turn() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &LIMIT), (named("Bear Cub"), &DOUBLE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let undrawn = put(&mut game, player, "Shock", Zone::Library);
        let first = put(&mut game, player, "Island", Zone::Library);

        game.draw_many_interruptible(player, 1);
        assert_eq!(drawn(&game, player), 1);
        assert_eq!(game.object_view(first).zone, Zone::Hand);
        assert_eq!(game.top_library_card(player), Some(undrawn));
        game.finish_cleanup();
        assert_eq!(drawn(&game, player), 0);
        game.draw_many_interruptible(player, 1);
        assert_eq!(drawn(&game, player), 1);
        assert_eq!(game.object_view(undrawn).zone, Zone::Hand);
    }
}

#[test]
fn empty_draw_wins_on_draw_step_after_drawing_the_last_card() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EMPTY_WIN)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        put(&mut game, player, "Hill Giant", Zone::Battlefield);
        clear_library(&mut game, player);
        let last = put(&mut game, player, "Island", Zone::Library);
        game.draw_many_interruptible(player, 1);
        assert_eq!(game.object_view(last).zone, Zone::Hand);
        assert_eq!(game.outcome(), None);
        assert_eq!(drawn(&game, player), 1);

        game.begin_step(Step::Upkeep);
        pass_pair(&mut game);
        assert_eq!(game.outcome(), Some(Outcome::Winner(player)));
        assert!(matches!(game.state.pending, Pending::Terminal));
        assert_eq!(drawn(&game, player), 1);
        assert!(!game.state.players[player.index()].attempted_empty_draw);
    }
}

#[test]
fn a_prevented_empty_draw_win_still_replaces_the_draw_and_finishes_the_spell() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &EMPTY_WIN),
        (named("Bear Cub"), &WIN_RESTRICTION),
        (named("Quick Study"), &DRAW_AND_GAIN),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let restriction = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    clear_library(&mut game, player);
    let draw_spell = put(&mut game, player, "Quick Study", Zone::Hand);
    let life = game.state.players[player.index()].life;

    cast(&mut game, draw_spell, None);
    settle(&mut game);
    assert_eq!(game.outcome(), None);
    assert_eq!(game.state.players[player.index()].life, life + 1);
    assert_eq!(drawn(&game, player), 0);
    assert!(!game.state.players[player.index()].attempted_empty_draw);

    game.move_object(restriction, Zone::Graveyard);
    clear_library(&mut game, player.other());
    game.draw_many_interruptible(player.other(), 1);
    assert!(game.state.players[player.other().index()].attempted_empty_draw);
    assert!(!game.state.players[player.index()].attempted_empty_draw);
}

#[test]
fn empty_draw_win_competes_with_exiling_and_skipping_in_owned_branches() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &EMPTY_WIN),
        (named("Quick Study"), &DRAW_AND_GAIN),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let win = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let skip = put(&mut game, player, "Living Conundrum", Zone::Battlefield);
    let draw_spell = put(&mut game, player, "Quick Study", Zone::Hand);
    let win = game.object_ref(win);
    let skip = game.object_ref(skip);
    let source = game.object_ref(draw_spell);
    clear_library(&mut game, player);
    game.replace_next_draw_with_top_exile_play(player, source);

    cast(&mut game, draw_spell, None);
    pass_pair(&mut game);
    let choice = game.observe(player).draw_replacement.unwrap();
    assert_eq!(choice.win_empty_sources, [win]);
    assert_eq!(choice.skip_empty_sources, [skip]);
    assert_eq!(choice.exile_sources, [source]);

    let before = game.snapshot();
    let action = Action::ChooseWinEmptyDrawReplacement { source: win };
    assert_eq!(
        game.apply(player.other(), action.clone()),
        Err(Error::WrongActor)
    );
    reject(
        &mut game,
        Action::ChooseWinEmptyDrawReplacement { source: skip },
    );
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut raw = game.clone();
    act(&mut raw, action);
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.outcome(), Some(Outcome::Winner(player)));
    assert_eq!(game.snapshot(), before);
    assert_eq!(drawn(&raw, player), 0);
    assert!(!raw.state.players[player.index()].attempted_empty_draw);

    let mut kept = game.clone();
    act(
        &mut kept,
        Action::ChooseSkipEmptyDrawReplacement { source: skip },
    );
    act(&mut game, Action::ChooseDrawExileReplacement { source });
    for (mut branch, destination) in [(game, Zone::Hand), (kept, Zone::Exile)] {
        assert_eq!(branch.outcome(), None);
        let next = put(&mut branch, player, "Shock", Zone::Library);
        branch.draw_many_interruptible(player, 1);
        assert_eq!(branch.object_view(next).zone, destination);
        branch.restore(&before).unwrap();
        assert_eq!(
            serde_json::to_value(branch.observe(player).draw_replacement.unwrap()).unwrap(),
            serde_json::to_value(&choice).unwrap()
        );
    }
}

#[test]
fn an_optional_draw_requires_the_whole_amount() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &LIMIT)]);
    for caster in [Player::P0, Player::P1] {
        let drawer = caster.other();
        let mut game = scenario(caster);
        let provider = put(&mut game, caster, "Hill Giant", Zone::Battlefield);
        let warden = put(&mut game, drawer, "Warden of the Woods", Zone::Battlefield);
        let spell = put(&mut game, caster, "Shock", Zone::Hand);
        let mut open = game.clone();
        open.move_object(provider, Zone::Graveyard);

        cast(&mut game, spell, Some(Target::Card(warden)));
        pass_pair(&mut game);
        assert_eq!(game.state.pending, Pending::Priority);
        assert_eq!(drawn(&game, drawer), 0);
        settle(&mut game);
        assert_eq!(drawn(&game, drawer), 0);

        cast(&mut open, spell, Some(Target::Card(warden)));
        pass_pair(&mut open);
        assert!(
            matches!(open.state.pending, Pending::EffectOptional { player, .. } if player == drawer)
        );
        act(&mut open, Action::ChooseOptional { accept: true });
        settle(&mut open);
        assert_eq!(drawn(&open, drawer), 2);
    }
}

#[test]
fn an_optional_draw_tests_the_recipient_instead_of_the_chooser() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &LIMIT)]);
    for caster in [Player::P0, Player::P1] {
        let drawer = caster.other();
        for restricted in [caster, drawer] {
            let mut game = scenario(caster);
            put(
                &mut game,
                restricted.other(),
                "Hill Giant",
                Zone::Battlefield,
            );
            put(
                &mut game,
                caster,
                "Alania, Divergent Storm",
                Zone::Battlefield,
            );
            game.draw_many_interruptible(restricted, 1);
            let spell = put(&mut game, caster, "Shock", Zone::Hand);
            cast(&mut game, spell, Some(Target::Player(drawer)));
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(drawer),
                },
            );
            pass_pair(&mut game);
            if restricted == caster {
                assert!(
                    matches!(game.state.pending, Pending::EffectOptional { player, .. } if player == caster)
                );
                act(&mut game, Action::ChooseOptional { accept: true });
                if game.legal_actions().contains(&Action::FinishStackTargets) {
                    act(&mut game, Action::FinishStackTargets);
                }
                settle(&mut game);
                assert_eq!(game.state.players[drawer.index()].life, 16);
            } else {
                assert_eq!(game.state.pending, Pending::Priority);
                settle(&mut game);
                assert_eq!(game.state.players[drawer.index()].life, 18);
            }
            assert_eq!(drawn(&game, drawer), 1);
        }
    }
}

#[test]
fn a_single_optional_discard_and_draw_cannot_be_accepted_for_a_partial_draw() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &LIMIT)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let limit = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let spell = put(
            &mut game,
            player,
            "Clive, Ifrit's Dominant // Ifrit, Warden of Inferno",
            Zone::Hand,
        );
        let kept = put(&mut game, player, "Shock", Zone::Hand);
        let mut unrestricted = game.clone();
        unrestricted.move_object(limit, Zone::Graveyard);

        cast(&mut game, spell, None);
        pass_pair(&mut game);
        pass_pair(&mut game);
        assert_eq!(game.state.pending, Pending::Priority);
        assert_eq!(drawn(&game, player), 0);
        assert_eq!(game.object_view(kept).zone, Zone::Hand);

        cast(&mut unrestricted, spell, None);
        pass_pair(&mut unrestricted);
        pass_pair(&mut unrestricted);
        assert!(
            matches!(unrestricted.state.pending, Pending::EffectOptional { player: chooser, .. } if chooser == player)
        );
        act(&mut unrestricted, Action::ChooseOptional { accept: true });
        act(&mut unrestricted, Action::Discard { card: kept });
        settle(&mut unrestricted);
        assert_eq!(unrestricted.object_view(kept).zone, Zone::Graveyard);
        assert_eq!(drawn(&unrestricted, player), 2);
    }
}

#[test]
fn an_optional_wheel_checks_compound_draws_but_leaves_a_separate_shuffle_available() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &LIMIT)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        for name in ["Raphael's Technique", "Step Between Worlds"] {
            let mut game = scenario(player);
            put(&mut game, player, "Hill Giant", Zone::Battlefield);
            game.draw_many_interruptible(opponent, 1);
            let hidden = put(&mut game, opponent, "Shock", Zone::Hand);
            let spell = put(&mut game, player, name, Zone::Hand);
            cast(&mut game, spell, None);
            pass_pair(&mut game);
            assert_eq!(game.actor(), Some(player));
            act(&mut game, Action::ChooseOptional { accept: false });
            if name == "Raphael's Technique" {
                assert_eq!(game.state.pending, Pending::Priority);
                assert_eq!(game.object_view(hidden).zone, Zone::Hand);
            } else {
                assert!(
                    matches!(game.state.pending, Pending::EffectOptional { player, .. } if player == opponent)
                );
                act(&mut game, Action::ChooseOptional { accept: true });
                settle(&mut game);
                assert_eq!(game.object_view(hidden).zone, Zone::Library);
            }
            assert_eq!(drawn(&game, opponent), 1);
        }
    }
}
