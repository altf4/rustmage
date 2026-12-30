//! Aether Revolt terminal replacement and simultaneous game-loss events.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const ANGEL: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ReplaceGameLossWithExileAndStartingLife],
    }],
    ..CardRules::EMPTY
};

fn angel() -> Card {
    Card::from_name("Serra Angel").unwrap()
}

#[test]
fn a_live_permanent_replaces_lethal_life_loss_and_exiles_itself() {
    let _rules = fixture_rules::activate(&[(angel(), &ANGEL)]);
    let attacker = Player::P0;
    let affected = attacker.other();
    let mut game = scenario(attacker);
    let source = put(&mut game, affected, "Serra Angel", Zone::Battlefield);
    let before = game.object_ref(source);
    game.state.players[affected.index()].life = 2;
    let spell = put(&mut game, attacker, "Shock", Zone::Hand);

    cast(&mut game, spell, Some(Target::Player(affected)));
    settle(&mut game);
    assert_eq!(game.outcome(), None);
    assert_eq!(game.state.players[affected.index()].life, 20);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    assert_ne!(game.object_ref(source), before);
}

const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::OPPOSING_CREATURES,
            predicates: &[],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(5),
                players: GroupDamagePlayers::BeforePermanents(PlayerSet::Opponent),
                target_amount: 0,
                exile_if_dies: None,
            },
        }],
    ),
    ..CardRules::EMPTY
};
const EXPLICIT_LOSS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::LoseGame(PlayerSet::Opponent),
            Instruction::gain_life(1),
        ],
    ),
    ..CardRules::EMPTY
};
const EXPLICIT_WIN: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::WinGame]),
    ..CardRules::EMPTY
};
const DOUBLE_GAIN: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::LifeGainDouble],
    }],
    ..CardRules::EMPTY
};

fn indexed_branch(game: &Game, action: Action) -> Game {
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(actor, game.revision(), index).unwrap();
    let mut raw = game.clone();
    act(&mut raw, action);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    raw
}

#[test]
fn simultaneous_losses_use_live_exact_life_and_apply_replacements_per_seat() {
    const CHECK: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::LoseGame(PlayerSet::LifeEquals(13)),
                Instruction::gain_life(2),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(angel(), &ANGEL), (Card::Divination, &CHECK)]);
    for caster in [Player::P0, Player::P1] {
        let opponent = caster.other();
        for (own, other, protect, expected) in [
            (12, 14, false, None),
            (13, 14, false, Some(Outcome::Winner(opponent))),
            (12, 13, false, Some(Outcome::Winner(caster))),
            (13, 13, false, Some(Outcome::Draw)),
            (13, 13, true, Some(Outcome::Winner(caster))),
            (13, 12, true, None),
        ] {
            let mut game = scenario(caster);
            let angel = protect.then(|| put(&mut game, caster, "Serra Angel", Zone::Battlefield));
            let spell = put(&mut game, caster, "Divination", Zone::Hand);
            cast(&mut game, spell, None);
            game.state.players[caster.index()].life = own;
            game.state.players[opponent.index()].life = other;
            act(&mut game, Action::Pass);
            let result = indexed_branch(&game, Action::Pass);
            assert_eq!(result.outcome(), expected, "{own} {other} {protect}");
            if let Some(id) = angel {
                assert_eq!(result.object_view(id).zone, Zone::Exile);
            }
            let after_replacement = if protect { 20 } else { own };
            assert_eq!(
                result.state.players[caster.index()].life,
                after_replacement + if expected.is_none() { 2 } else { 0 }
            );
        }
    }
}

#[test]
fn the_affected_player_chooses_a_source_and_resolves_the_simultaneous_move() {
    let sweeper = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[
        (angel(), &ANGEL),
        (sweeper, &SWEEP),
        (Card::HillGiant, &DOUBLE_GAIN),
    ]);
    let attacker = Player::P0;
    let affected = attacker.other();
    let mut game = scenario(attacker);
    let first = put(&mut game, affected, "Serra Angel", Zone::Battlefield);
    let second = put(&mut game, affected, "Serra Angel", Zone::Battlefield);
    let foreign = put(&mut game, attacker, "Serra Angel", Zone::Battlefield);
    let doubler = put(&mut game, affected, "Hill Giant", Zone::Battlefield);
    let source = [first, second].map(|id| game.object_ref(id));
    let foreign = game.object_ref(foreign);
    let spell = spawn(&mut game, attacker, sweeper, Zone::Hand);
    game.state.players[affected.index()].life = 3;
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    let choice = game.observe(affected).game_loss_replacement.unwrap();
    assert_eq!(choice.sources, source);
    assert!(!choice.choosing_destination);
    assert!(game.observe(attacker).game_loss_replacement.is_none());
    reject(
        &mut game,
        Action::ChooseGameLossReplacement { source: foreign },
    );
    let root = game.snapshot();

    for (index, selected) in source.into_iter().enumerate() {
        let mut branch = indexed_branch(
            &game,
            Action::ChooseGameLossReplacement { source: selected },
        );
        let choice = branch.observe(affected).game_loss_replacement.unwrap();
        assert_eq!(choice.sources, [selected]);
        assert!(choice.choosing_destination);
        let destination = branch.snapshot();
        for exile in [false, true] {
            let mut result = indexed_branch(&branch, Action::ChooseGameLossDestination { exile });
            assert_eq!(result.outcome(), None);
            // The doubler was active as the simultaneous SBA event began.
            assert_eq!(result.state.players[affected.index()].life, 42);
            assert_eq!(result.object_view(doubler).zone, Zone::Graveyard);
            assert_eq!(
                result.object_view(source[1 - index].card).zone,
                Zone::Graveyard
            );
            assert_eq!(
                result.object_view(selected.card).zone,
                if exile { Zone::Exile } else { Zone::Graveyard }
            );
            result.restore(&destination).unwrap();
            assert_eq!(result.snapshot(), destination);
        }
        branch.restore(&root).unwrap();
        assert_eq!(branch.snapshot(), root);
    }
}

#[test]
fn explicit_loss_is_replaced_and_win_and_concession_bypass_the_effect() {
    let spell = Card::from_name("Divination").unwrap();
    let attacker = Player::P0;
    let affected = attacker.other();
    for (rules, winner) in [(&EXPLICIT_LOSS, None), (&EXPLICIT_WIN, Some(attacker))] {
        let _rules = fixture_rules::activate(&[(angel(), &ANGEL), (spell, rules)]);
        let mut game = scenario(attacker);
        let source = put(&mut game, affected, "Serra Angel", Zone::Battlefield);
        let spell = spawn(&mut game, attacker, spell, Zone::Hand);
        game.state.players[affected.index()].life = 33;
        let mut concede = game.clone();
        concede.apply(affected, Action::Concede).unwrap();
        assert_eq!(concede.outcome(), Some(Outcome::Winner(attacker)));
        assert_eq!(concede.object_view(source).zone, Zone::Battlefield);
        cast(&mut game, spell, None);
        settle(&mut game);
        assert_eq!(game.outcome(), winner.map(Outcome::Winner));
        if winner.is_none() {
            assert_eq!(game.object_view(source).zone, Zone::Exile);
            assert_eq!(game.state.players[affected.index()].life, 20);
            assert_eq!(game.state.players[affected.index()].life_lost_this_turn, 13);
            assert_eq!(game.state.players[attacker.index()].life, 21);
        } else {
            assert_eq!(game.object_view(source).zone, Zone::Battlefield);
            assert_eq!(game.state.players[affected.index()].life, 33);
        }
    }
}

#[test]
fn replaced_empty_draw_does_not_repeat_until_another_failed_draw() {
    let _rules = fixture_rules::activate(&[(angel(), &ANGEL)]);
    let affected = Player::P0;
    let mut game = scenario(affected);
    let source = put(&mut game, affected, "Serra Angel", Zone::Battlefield);
    while let Some(card) = game.top_library_card(affected) {
        game.move_object(card, Zone::Exile);
    }
    game.state.players[affected.index()].life = 11;
    let first = put(&mut game, affected, "Divination", Zone::Hand);
    let second = put(&mut game, affected, "Divination", Zone::Hand);
    cast(&mut game, first, None);
    settle(&mut game);
    assert_eq!(game.outcome(), None);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    assert_eq!(game.state.players[affected.index()].life, 20);
    cast(&mut game, second, None);
    settle(&mut game);
    assert_eq!(game.outcome(), Some(Outcome::Winner(affected.other())));
}

#[test]
fn persistent_poison_and_another_players_simultaneous_loss_remain_effective() {
    const BOTH: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::damage_players(PlayerSet::Each, 5)],
        ),
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Flame Rift").unwrap();
    let _rules = fixture_rules::activate(&[(angel(), &ANGEL), (spell, &BOTH)]);
    let attacker = Player::P0;
    let affected = attacker.other();

    let mut poison = scenario(attacker);
    let source = put(&mut poison, attacker, "Serra Angel", Zone::Battlefield);
    poison.state.players[attacker.index()].add_player_counter(PlayerCounterKind::Poison, 10);
    act(&mut poison, Action::Pass);
    assert_eq!(poison.object_view(source).zone, Zone::Exile);
    assert_eq!(poison.outcome(), Some(Outcome::Winner(affected)));

    let mut both = scenario(attacker);
    let source = put(&mut both, affected, "Serra Angel", Zone::Battlefield);
    for player in &mut both.state.players {
        player.life = 3;
    }
    let spell = spawn(&mut both, attacker, spell, Zone::Hand);
    cast(&mut both, spell, None);
    settle(&mut both);
    assert_eq!(both.object_view(source).zone, Zone::Exile);
    assert_eq!(both.state.players[affected.index()].life, 20);
    assert_eq!(both.outcome(), Some(Outcome::Winner(affected)));
}
