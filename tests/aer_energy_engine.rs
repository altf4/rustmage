use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ENERGY: PlayerCounterKind = PlayerCounterKind::Energy;
const TWO: PlayerCounterCost = PlayerCounterCost {
    kind: ENERGY,
    amount: 2,
};

const PRODUCER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: ENERGY,
            amount: AmountValue::Fixed(2),
        }],
    ),
    ..CardRules::EMPTY
};

const TAP_PAYMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ActivationPlayerCounterCost(TWO),
            Instruction::GainLife(PlayerSet::Controller, 3),
        ],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    ..CardRules::EMPTY
};

fn activate_source(game: &mut Game, source: CardId) {
    choose(game, |action| {
        matches!(
            *action,
            Action::Activate { card, ability: 0, .. }
                | Action::AnnounceActivate { card, ability: 0, .. }
                if card == source
        )
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn energy_activation_rejects_missing_counters_then_commits_exact_energy_with_tap() {
    let gear = Card::from_name("Mind Stone").unwrap();
    let gain = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(gear, &TAP_PAYMENT), (gain, &PRODUCER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let gear = spawn(&mut game, player, gear, Zone::Battlefield);
        let spell = spawn(&mut game, player, gain, Zone::Hand);
        game.state.players[player.index()].add_player_counter(PlayerCounterKind::Experience, 6);
        game.state.players[player.other().index()].add_player_counter(ENERGY, 9);
        reject(
            &mut game,
            Action::AnnounceActivate {
                card: gear,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        reject(
            &mut game,
            Action::Activate {
                card: gear,
                ability: 0,
                target: None,
                payment: [0; 6],
                counter_payment: Counters::default(),
            },
        );
        assert!(!game.object_view(gear).tapped);

        cast(&mut game, spell, None);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].player_counter(ENERGY), 2);
        let checkpoint = game.snapshot();
        let mut peer = game.clone();
        let index = game
            .legal_actions()
            .iter()
            .position(|row| matches!(row, Action::Activate { card, ability: 0, .. } | Action::AnnounceActivate { card, ability: 0, .. } if *card == gear))
            .unwrap();
        peer.apply_index(player, peer.revision(), index).unwrap();
        if matches!(peer.state.pending, Pending::PayCosts { .. }) {
            pay(&mut peer);
        }
        activate_source(&mut game, gear);
        assert_eq!(game.snapshot(), peer.snapshot());
        assert!(game.object_view(gear).tapped);
        assert_eq!(game.state.players[player.index()].player_counter(ENERGY), 0);
        assert_eq!(
            game.state.players[player.index()].player_counter(PlayerCounterKind::Experience),
            6
        );
        assert_eq!(
            game.state.players[player.other().index()].player_counter(ENERGY),
            9
        );
        assert_eq!(game.state.players[player.index()].life, 20);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 23);
        peer.restore(&checkpoint).unwrap();
        assert_eq!(peer.snapshot(), checkpoint);
    }
}

const OPTIONAL_PAYMENT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Controller,
                kind: ENERGY,
                amount: AmountValue::Fixed(2),
            },
            Instruction::MayPayPlayerCounters { cost: TWO, skip: 1 },
            Instruction::GainLife(PlayerSet::Controller, 3),
        ],
    ),
    ..CardRules::EMPTY
};

const RAMPAGER: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PayPlayerCountersOrSkip { cost: TWO, skip: 1 },
            Instruction::Skip(2),
            Instruction::ReturnSourceToHand(TargetZone::Battlefield),
            Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Controller,
                kind: ENERGY,
                amount: AmountValue::Fixed(1),
            },
        ],
    }],
    ..CardRules::EMPTY
};

const EXILE_PAYMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            exile_self: true,
            ..TAP_PAYMENT.activated[0].cost
        },
        ..TAP_PAYMENT.activated[0]
    }],
    ..CardRules::EMPTY
};
const SACRIFICE_PAYMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            sacrifice: true,
            ..TAP_PAYMENT.activated[0].cost
        },
        ..TAP_PAYMENT.activated[0]
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn optional_energy_payment_uses_the_settled_gain_and_allows_declining() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &OPTIONAL_PAYMENT)]);
    let payer = Player::P0;
    let mut game = scenario(payer);
    let spell = spawn(&mut game, payer, spell, Zone::Hand);
    let mut prohibited = game.clone();
    put(
        &mut prohibited,
        payer.other(),
        "Solemnity",
        Zone::Battlefield,
    );
    prohibited.state.players[payer.index()].add_player_counter(ENERGY, 1);
    cast(&mut prohibited, spell, None);
    settle(&mut prohibited);
    assert_eq!(
        prohibited.state.players[payer.index()].player_counter(ENERGY),
        1
    );
    assert_eq!(prohibited.state.players[payer.index()].life, 20);

    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(payer));
    assert_eq!(game.state.players[payer.index()].player_counter(ENERGY), 2);
    assert_eq!(game.object_view(spell).zone, Zone::Stack);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(
        declined.state.players[payer.index()].player_counter(ENERGY),
        2
    );
    assert_eq!(declined.state.players[payer.index()].life, 20);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.state.players[payer.index()].player_counter(ENERGY), 0);
    assert_eq!(game.state.players[payer.index()].life, 23);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn mandatory_energy_payment_returns_the_entrant_or_pays_without_a_choice() {
    let fixture = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &RAMPAGER)]);
    let payer = Player::P0;
    let mut game = scenario(payer);
    let rampager = spawn(&mut game, payer, fixture, Zone::Hand);
    let removal = put(&mut game, payer.other(), "Murder", Zone::Hand);

    cast(&mut game, rampager, None);
    pass_pair(&mut game);
    let mut departed = game.clone();
    if departed.actor() == Some(payer) {
        act(&mut departed, Action::Pass);
    }
    cast(&mut departed, removal, Some(Target::Card(rampager)));
    settle(&mut departed);
    assert_eq!(departed.object_view(rampager).zone, Zone::Graveyard);
    assert_eq!(
        departed.state.players[payer.index()].player_counter(ENERGY),
        1
    );

    settle(&mut game);
    assert_eq!(game.object_view(rampager).zone, Zone::Hand);
    assert_eq!(game.state.players[payer.index()].player_counter(ENERGY), 1);
    cast(&mut game, rampager, None);
    settle(&mut game);
    assert_eq!(game.object_view(rampager).zone, Zone::Hand);
    assert_eq!(game.state.players[payer.index()].player_counter(ENERGY), 2);
    cast(&mut game, rampager, None);
    settle(&mut game);
    assert_eq!(game.object_view(rampager).zone, Zone::Battlefield);
    assert_eq!(game.state.players[payer.index()].player_counter(ENERGY), 0);
}

#[test]
fn energy_and_exact_source_departure_are_both_paid_before_effects_resolve() {
    let source = Card::from_name("Mind Stone").unwrap();
    for (rules, destination) in [
        (&EXILE_PAYMENT, Zone::Exile),
        (&SACRIFICE_PAYMENT, Zone::Graveyard),
    ] {
        let _rules = fixture_rules::activate(&[(source, rules)]);
        let payer = Player::P0;
        let mut game = scenario(payer);
        let source = spawn(&mut game, payer, source, Zone::Battlefield);
        game.state.players[payer.index()].add_player_counter(ENERGY, 3);
        activate_source(&mut game, source);
        assert_eq!(game.object_view(source).zone, destination);
        assert_eq!(game.state.players[payer.index()].player_counter(ENERGY), 1);
        assert_eq!(game.state.players[payer.index()].life, 20);
        settle(&mut game);
        assert_eq!(game.state.players[payer.index()].life, 23);
    }
}
