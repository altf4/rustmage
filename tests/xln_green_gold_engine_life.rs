//! Targeted fixed life uses the exact legal player and normal life events.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const FIXED_LIFE: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 10,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(-10),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        program: &[Instruction::SetPlayersLife {
            players: PlayerSet::Targeted,
            value: ResolvedStatValue::Fixed(1),
        }],
        cycling: false,
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn fixed_life_can_target_either_player_and_runs_gain_and_loss_rules() {
    let definition = Card::from_name("Sorin, Vampire Lord").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &FIXED_LIFE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut initial = scenario(player);
    let source = spawn(&mut initial, player, definition, Zone::Hand);
    cast(&mut initial, source, None);
    settle(&mut initial);
    initial.state.players[opponent.index()].life = 4;
    initial.state.players[player.index()].life = 8;

    let resolve = |game: &mut Game, target: Player| {
        act(
            game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            game,
            Action::ChooseTarget {
                target: Target::Player(target),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(game, Action::FinishTargets);
        }
        if game
            .legal_actions()
            .iter()
            .any(|action| matches!(action, Action::PayCosts { .. }))
        {
            pay(game);
        }
        settle(game);
    };
    let mut target_self = initial.clone();
    resolve(&mut target_self, player);
    assert_eq!(target_self.state.players[player.index()].life, 1);
    assert_eq!(target_self.state.players[opponent.index()].life, 4);
    assert_eq!(target_self.object_view(source).zone, Zone::Graveyard);

    let mut target_other = initial.clone();
    resolve(&mut target_other, opponent);
    assert_eq!(target_other.state.players[player.index()].life, 8);
    assert_eq!(target_other.state.players[opponent.index()].life, 1);
    assert_eq!(
        target_other.state.players[opponent.index()].life_lost_this_turn,
        3
    );

    let mut replacement = initial.clone();
    put(
        &mut replacement,
        player,
        "Bloodletter of Aclazotz",
        Zone::Battlefield,
    );
    resolve(&mut replacement, opponent);
    assert_eq!(replacement.state.players[opponent.index()].life, -2);
    assert_eq!(
        replacement.state.players[opponent.index()].life_lost_this_turn,
        6
    );

    put(&mut initial, player, "Lich's Mastery", Zone::Battlefield);
    initial.state.players[player.index()].life = 0;
    resolve(&mut initial, player);
    let state = &initial.state.players[player.index()];
    assert_eq!(state.life, 1);
    assert_eq!(state.life_gained_this_turn, 1);
    assert_eq!(state.cards_drawn_this_turn, 1);
}
