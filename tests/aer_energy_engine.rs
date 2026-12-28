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
