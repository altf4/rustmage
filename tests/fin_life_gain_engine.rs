//! Additive and doubling life-gain effects act on the same real life event.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::engine::ability_world::CharacteristicWorld as _;
use rustmage_core::{cards::*, engine::*};

const DOUBLE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::LifeGainDouble],
    }],
    ..CardRules::EMPTY
};
const PROHIBIT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantGainLife],
    }],
    ..CardRules::EMPTY
};
const GAIN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::gain_life(3), Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
const BATCH_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::damage_players(PlayerSet::Each, 2)],
    ),
    keywords: Keywords::LIFELINK,
    ..CardRules::EMPTY
};

fn resolve_spell(game: &mut Game, player: Player, name: &str) {
    let spell = put(game, player, name, Zone::Hand);
    cast(game, spell, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn life(game: &Game, player: Player) -> i128 {
    game.state.players[player.index()].life
}

fn choose_effect(game: &Game, source: CardId) -> Action {
    let source = game.object_ref(source);
    game.legal_actions()
        .into_iter()
        .find(
            |action| matches!(action, Action::ChooseReplacement { source: s, .. } if *s == source),
        )
        .expect("exact life replacement")
}

#[test]
fn affected_player_orders_noncommuting_amounts_with_owned_raw_index_and_restore() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Swiftfoot Boots").unwrap(), &DOUBLE),
        (Card::from_name("Opt").unwrap(), &GAIN),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let wind = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    let angel = put(&mut game, player, "Angel of Vitality", Zone::Battlefield);
    resolve_spell(&mut game, player, "Opt");
    assert_eq!(game.state.pending, Pending::LifeGainReplacement { player });
    assert_eq!(life(&game, player), 20);
    assert_eq!(game.hand_count(player), 0);
    let own = game.observe(player).life_gain_replacement_choice.unwrap();
    assert_eq!(own.amount, 3);
    assert_eq!(own.effects.len(), 2);
    let opponent = game.observe(player.other());
    assert!(opponent.life_gain_replacement_choice.is_none());
    assert!(
        !opponent
            .actions
            .iter()
            .any(|action| matches!(action, Action::ChooseReplacement { .. }))
    );

    let add = choose_effect(&game, angel);
    let double = choose_effect(&game, wind);
    let saved = game.snapshot();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == add)
        .unwrap();
    let mut indexed = game.clone();
    let mut raw = game.clone();
    let stale = Action::ChooseReplacement {
        source: ObjectRef {
            card: wind,
            generation: game.object_ref(wind).generation + 1,
        },
        ability: 0,
    };
    reject(&mut game, stale);
    act(&mut raw, add.clone());
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(indexed.snapshot(), raw.snapshot());
    assert_eq!(life(&raw, player), 28);
    assert_eq!(raw.hand_count(player), 1);
    assert_eq!(
        raw.state.players[player.index()].life_gain_events_this_turn,
        1
    );

    indexed.restore(&saved).unwrap();
    assert_eq!(
        indexed.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, double);
    assert_eq!(life(&indexed, player), 27);
    assert_eq!(indexed.hand_count(player), 1);
    assert_eq!(game.snapshot(), saved);
}

#[test]
fn identical_doublers_stack_and_prohibition_produces_no_life_event() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Swiftfoot Boots").unwrap(), &DOUBLE),
        (Card::from_name("Bear Cub").unwrap(), &PROHIBIT),
        (Card::from_name("Opt").unwrap(), &GAIN),
    ]);
    let player = Player::P0;
    for prohibited in [false, true] {
        let mut game = scenario(player);
        for _ in 0..2 {
            put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
        }
        put(
            &mut game,
            player.other(),
            "Swiftfoot Boots",
            Zone::Battlefield,
        );
        if prohibited {
            put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
            put(&mut game, player, "Angel of Vitality", Zone::Battlefield);
        }
        resolve_spell(&mut game, player, "Opt");
        assert_eq!(game.state.pending, Pending::Priority);
        assert_eq!(life(&game, player), if prohibited { 20 } else { 32 });
        assert_eq!(game.hand_count(player), 1);
        assert_eq!(
            game.state.players[player.index()].life_gain_events_this_turn,
            u64::from(!prohibited)
        );
    }
}

#[test]
fn lifelink_freezes_one_gain_per_source_before_any_damage_results_commit() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Swiftfoot Boots").unwrap(), &DOUBLE),
        (Card::from_name("Shock").unwrap(), &BATCH_DAMAGE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    let angel = put(&mut game, player, "Angel of Vitality", Zone::Battlefield);
    resolve_spell(&mut game, player, "Shock");
    assert_eq!(game.state.pending, Pending::LifeGainReplacement { player });
    assert_eq!(
        game.observe(player)
            .life_gain_replacement_choice
            .unwrap()
            .amount,
        4
    );
    assert_eq!(life(&game, player), 20);
    assert_eq!(life(&game, player.other()), 20);

    let add = choose_effect(&game, angel);
    act(&mut game, add);
    assert_eq!(life(&game, player), 28);
    assert_eq!(life(&game, player.other()), 18);
    let state = &game.state.players[player.index()];
    assert_eq!(state.life_gained_this_turn, 10);
    assert_eq!(state.life_gain_events_this_turn, 1);
}

#[test]
fn ambiguous_life_gains_require_a_real_player_choice() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Swiftfoot Boots").unwrap(), &DOUBLE),
        (Card::from_name("Opt").unwrap(), &GAIN),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let doubles = [0, 1].map(|_| put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield));
    let adds = [0, 1].map(|_| put(&mut game, player, "Angel of Vitality", Zone::Battlefield));
    let goal = funding::FundingGoal {
        actor: player,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let before = game.snapshot();
    let projected = funding::FundingState::from_game(&game, &goal);
    assert!(!projected.visit_projected_life_gains(&[(player, 3)], &mut |_| true));
    assert!(!game.visit_projected_event(&|g| g.gain_life(player, 3), &mut |_| true));
    assert_eq!(game.snapshot(), before);

    resolve_spell(&mut game, player, "Opt");
    let [a, b] = adds;
    let [d, e] = doubles;
    for (order, amount) in [
        (&[d, e][..], 14),
        (&[d, a, e][..], 15),
        (&[d, a, b][..], 16),
        (&[a, d, e][..], 17),
        (&[a, d, b][..], 18),
        (&[a, b][..], 20),
    ] {
        let mut branch = game.clone();
        for &id in order {
            let action = choose_effect(&branch, id);
            act(&mut branch, action);
        }
        assert_eq!(life(&branch, player), 20 + amount);
        assert_eq!(branch.hand_count(player), 1);
    }
}

const CONVERT_GAIN: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentLifeGainBecomesLoss],
    }],
    ..CardRules::EMPTY
};

#[test]
fn gain_to_loss_ends_gain_replacements_and_keeps_ordered_life_events_across_forks() {
    let remedy = Card::from_name("Rest in Peace").unwrap();
    let doubler = Card::from_name("Swiftfoot Boots").unwrap();
    let _rules = fixture_rules::activate(&[
        (remedy, &CONVERT_GAIN),
        (doubler, &DOUBLE),
        (Card::from_name("Opt").unwrap(), &GAIN),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let convert = put(&mut game, opponent, remedy.name(), Zone::Battlefield);
    let duplicate = put(&mut game, opponent, remedy.name(), Zone::Battlefield);
    let double = put(&mut game, player, doubler.name(), Zone::Battlefield);
    let witness = put(&mut game, player, "Ajani's Pridemate", Zone::Battlefield);
    put(&mut game, player, "Island", Zone::Library);
    resolve_spell(&mut game, player, "Opt");
    let view = game.observe(player).life_gain_replacement_choice.unwrap();
    assert_eq!(view.amount, 3);
    assert_eq!(view.effects.len(), 3);
    assert!(
        game.observe(opponent)
            .life_gain_replacement_choice
            .is_none()
    );
    let saved = game.snapshot();
    for (source, loss) in [(convert, 3), (duplicate, 3), (double, 6)] {
        let action = choose_effect(&game, source);
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        let mut raw = game.clone();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut raw, action.clone());
        settle(&mut raw);
        settle(&mut indexed);
        assert_eq!(raw.snapshot(), indexed.snapshot());
        let state = &raw.state.players[player.index()];
        assert_eq!(state.life, 20 - i128::from(loss));
        assert_eq!(state.life_lost_this_turn, loss as u128);
        assert_eq!(state.life_gained_this_turn, 0);
        assert_eq!(state.life_gain_events_this_turn, 0);
        assert_eq!(raw.counter_count(witness, CounterKind::PlusOne), 0);
        assert_eq!(raw.hand_count(player), 1);
        indexed.restore(&saved).unwrap();
        act(&mut indexed, action);
        settle(&mut indexed);
        assert_eq!(raw.snapshot(), indexed.snapshot());
    }
}

#[test]
fn converted_gains_use_loss_replacements_but_a_gain_prohibition_still_prevents_the_event() {
    let remedy = Card::from_name("Rest in Peace").unwrap();
    let _rules = fixture_rules::activate(&[(remedy, &CONVERT_GAIN), (Card::HillGiant, &PROHIBIT)]);
    let provider = Player::P1;
    let gainer = provider.other();
    let mut game = scenario(provider);
    put(&mut game, provider, remedy.name(), Zone::Battlefield);
    put(
        &mut game,
        provider,
        "Bloodletter of Aclazotz",
        Zone::Battlefield,
    );
    game.gain_life(gainer, 3);
    game.gain_life(provider, 3);
    assert_eq!(life(&game, gainer), 14);
    assert_eq!(life(&game, provider), 23);
    assert_eq!(game.state.players[gainer.index()].life_lost_this_turn, 6);
    assert_eq!(
        game.state.players[provider.index()].life_gain_events_this_turn,
        1
    );
    put(&mut game, provider, "Hill Giant", Zone::Battlefield);
    game.gain_life(gainer, 3);
    game.gain_life(provider, 3);
    assert_eq!(life(&game, gainer), 14);
    assert_eq!(life(&game, provider), 23);
}

#[test]
fn lifelink_converted_to_loss_preserves_both_players_damage_and_the_single_gain_event() {
    let remedy = Card::from_name("Rest in Peace").unwrap();
    let _rules = fixture_rules::activate(&[(remedy, &CONVERT_GAIN), (Card::Shock, &BATCH_DAMAGE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, opponent, remedy.name(), Zone::Battlefield);
    resolve_spell(&mut game, player, "Shock");
    assert_eq!(life(&game, player), 14);
    assert_eq!(life(&game, opponent), 18);
    let player = &game.state.players[player.index()];
    assert_eq!(
        (player.life_lost_this_turn, player.life_gained_this_turn),
        (6, 0)
    );
    assert_eq!(player.life_gain_events_this_turn, 0);
}

#[test]
fn keeping_a_mana_activation_replays_the_frozen_converted_gain_once() {
    const GAIN_LAND: CardRules = CardRules {
        effect: Effect::Land,
        activated: &[ActivatedAbility::tap(&[
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Blue, 1)),
            Instruction::gain_life(2),
        ])],
        ..CardRules::EMPTY
    };
    let remedy = Card::from_name("Rest in Peace").unwrap();
    let land = Card::from_name("Radiant Fountain").unwrap();
    let _rules = fixture_rules::activate(&[(remedy, &CONVERT_GAIN), (land, &GAIN_LAND)]);
    let caster = Player::P0;
    let mut game = scenario(caster);
    put(&mut game, caster.other(), remedy.name(), Zone::Battlefield);
    let producer = put(&mut game, caster, land.name(), Zone::Battlefield);
    let spell = put(&mut game, caster, "Opt", Zone::Hand);
    game.state.players[caster.index()].mana = [0; 6];
    game.state.cast_rollback = Some(Box::new(cast_rollback::CastRollback::new(
        game.state.clone(),
        caster,
        spell,
    )));
    // Life-affecting mana activations are priority-only. Record the actual
    // activation to test keeping its outcome after a cancelled proposal.
    let production = game
        .legal_actions()
        .into_iter()
        .find(|action| {
            matches!(action, Action::ActivateMana { card, .. } | Action::TapMana { card } if *card == producer)
        })
        .unwrap();
    record_mana_receipt(&mut game, production);
    assert_eq!(life(&game, caster), 18);
    game.finish_cast_rollback(false);
    assert_eq!(game.state.pending, Pending::ManaRollback { player: caster });
    let snapshot = game.snapshot();
    for keep in [true, false] {
        let action = Action::ChooseManaRollback { keep };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        let mut raw = game.clone();
        let mut indexed = game.clone();
        indexed.apply_index(caster, game.revision(), index).unwrap();
        act(&mut raw, action.clone());
        assert_eq!(raw.snapshot(), indexed.snapshot());
        let state = &raw.state.players[caster.index()];
        assert_eq!(state.life, if keep { 18 } else { 20 });
        assert_eq!(state.life_lost_this_turn, if keep { 2 } else { 0 });
        assert_eq!(state.life_gained_this_turn, 0);
        assert_eq!(raw.object_view(producer).tapped, keep);
        assert_eq!(raw.object_view(spell).zone, Zone::Hand);
        indexed.restore(&snapshot).unwrap();
        act(&mut indexed, action);
        assert_eq!(raw.snapshot(), indexed.snapshot());
    }
}

#[test]
fn simultaneous_converted_lifelink_reaches_one_lethal_life_total_replacement() {
    let remedy = Card::from_name("Rest in Peace").unwrap();
    let _rules = fixture_rules::activate(&[(remedy, &CONVERT_GAIN)]);
    let player = Player::P0;
    let opponent = player.other();
    for prevent_one in [false, true] {
        let mut game = scenario(player);
        game.state.players[player.index()].life = 3;
        put(&mut game, opponent, remedy.name(), Zone::Battlefield);
        let angel = put(&mut game, player, "Enduring Angel", Zone::Battlefield);
        let first = put(&mut game, player, "Vampire Nighthawk", Zone::Battlefield);
        let second = put(&mut game, player, "Vampire Nighthawk", Zone::Battlefield);
        if prevent_one {
            let shield = put(&mut game, player, "Mending Hands", Zone::Hand);
            cast(&mut game, shield, Some(Target::Card(first)));
            settle(&mut game);
        }

        let fight = put(&mut game, player, "Pit Fight", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: fight });
        act(&mut game, Action::ChooseSpellCost { cost: 0 });
        for creature in [first, second] {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(creature),
                },
            );
        }
        pay(&mut game);
        act(&mut game, Action::Pass);
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == Action::Pass)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(opponent, game.revision(), index)
            .unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());

        assert_eq!(game.outcome(), None);
        assert_eq!(life(&game, opponent), 20);
        assert_eq!(life(&game, player), if prevent_one { 1 } else { 3 });
        assert_eq!(game.is_transformed(angel), !prevent_one);
        assert_eq!(game.state.players[player.index()].life_gained_this_turn, 0);
        assert_eq!(
            game.state.players[player.index()].life_lost_this_turn,
            if prevent_one { 2 } else { 0 }
        );
    }
}

#[test]
fn converted_lifelink_and_direct_damage_share_the_lethal_life_replacement() {
    let remedy = Card::from_name("Rest in Peace").unwrap();
    let _rules = fixture_rules::activate(&[(remedy, &CONVERT_GAIN), (Card::Shock, &BATCH_DAMAGE)]);
    let player = Player::P0;
    let opponent = player.other();
    for prevent_direct in [false, true] {
        let mut game = scenario(player);
        game.state.players[player.index()].life = 5;
        put(&mut game, opponent, remedy.name(), Zone::Battlefield);
        let angel = put(&mut game, player, "Enduring Angel", Zone::Battlefield);
        if prevent_direct {
            let shield = put(&mut game, player, "Mending Hands", Zone::Hand);
            cast(&mut game, shield, Some(Target::Player(player)));
            settle(&mut game);
        }

        resolve_spell(&mut game, player, "Shock");
        assert_eq!(game.outcome(), None);
        assert_eq!(life(&game, player), 3);
        assert_eq!(life(&game, opponent), 18);
        assert_eq!(game.is_transformed(angel), !prevent_direct);
        assert_eq!(game.state.players[player.index()].life_lost_this_turn, 2);
        assert_eq!(game.state.players[player.index()].life_gained_this_turn, 0);
        assert_eq!(
            game.state.players[player.index()].damage_received_this_turn,
            if prevent_direct { 0 } else { 2 }
        );
    }
}
