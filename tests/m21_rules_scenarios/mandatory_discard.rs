//! Mandatory private discard choices and fallback from the committed discard batch.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const LILIANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            loyalty: Some(1),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::DiscardEachOrOpponentLosesLife(3)],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn activate(game: &mut Game, controller: Player) {
    let source = put(game, controller, "Elspeth, Storm Slayer", Zone::Battlefield);
    game.add_counter(source, CounterKind::Loyalty, 4);
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
    assert_eq!(game.object_view(source).counters.loyalty, 5);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn life(game: &Game, player: Player) -> i128 {
    game.state.players[player.index()].life
}

#[test]
fn choices_stay_private_until_both_mandatory_discards_commit() {
    let carrier = Card::from_name("Elspeth, Storm Slayer").unwrap();
    let _rules = fixture_rules::activate(&[(carrier, &LILIANA)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let first = put(&mut game, player, "Island", Zone::Hand);
        let alternate = put(&mut game, player, "Mountain", Zone::Hand);
        let second = put(&mut game, opponent, "Plains", Zone::Hand);
        activate(&mut game, player);
        assert_eq!(game.actor(), Some(player));
        assert!(game.observe(opponent).optional_effect_discards.is_none());
        reject(&mut game, Action::ChooseOptional { accept: false });
        reject(&mut game, Action::Discard { card: second });

        let start = game.snapshot();
        let choice = Action::Discard { card: first };
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == choice)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, revision, index).unwrap();
        act(&mut game, choice);
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert_eq!(game.actor(), Some(opponent));
        assert_eq!(game.object_view(first).zone, Zone::Hand);
        assert_eq!(game.object_view(second).zone, Zone::Hand);
        assert_eq!(game.observe(player).effect_discards, [first]);
        let original = game.observe(opponent);
        assert!(original.effect_discards.is_empty());
        assert!(
            original
                .objects
                .iter()
                .all(|object| object.id != first && object.id != alternate)
        );

        indexed.restore(&start).unwrap();
        act(&mut indexed, Action::Discard { card: alternate });
        let mut private_other_branch = indexed.observe(opponent);
        private_other_branch.revision = original.revision;
        assert_eq!(
            serde_json::to_value(original).unwrap(),
            serde_json::to_value(private_other_branch).unwrap(),
        );

        reject(&mut game, Action::ChooseOptional { accept: false });
        act(&mut game, Action::Discard { card: second });
        act(&mut indexed, Action::Discard { card: second });
        settle(&mut game);
        settle(&mut indexed);
        assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        assert_eq!(indexed.object_view(first).zone, Zone::Hand);
        assert_eq!(indexed.object_view(alternate).zone, Zone::Graveyard);
        for game in [&game, &indexed] {
            assert_eq!(game.object_view(second).zone, Zone::Graveyard);
            assert_eq!((life(game, player), life(game, opponent)), (20, 20));
        }
    }
}

struct ClearPrevention;

impl Drop for ClearPrevention {
    fn drop(&mut self) {
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|target| target.set(None));
    }
}

#[test]
fn only_the_opponent_loses_life_if_the_actual_discard_count_is_zero() {
    let carrier = Card::from_name("Elspeth, Storm Slayer").unwrap();
    let _rules = fixture_rules::activate(&[(carrier, &LILIANA)]);
    let player = Player::P0;
    let opponent = player.other();

    for own_card in [false, true] {
        let mut game = scenario(player);
        let card = own_card.then(|| put(&mut game, player, "Mountain", Zone::Hand));
        activate(&mut game, player);
        if let Some(card) = card {
            act(&mut game, Action::Discard { card });
            assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        }
        settle(&mut game);
        assert_eq!((life(&game, player), life(&game, opponent)), (20, 17));
    }

    for prevented in [false, true] {
        let mut game = scenario(player);
        if !prevented {
            put(&mut game, player, "Rest in Peace", Zone::Battlefield);
        }
        let chosen = put(&mut game, opponent, "Plains", Zone::Hand);
        activate(&mut game, player);
        assert_eq!(game.actor(), Some(opponent));
        {
            let _clear = ClearPrevention;
            if prevented {
                zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|target| {
                    target.set(Some(game.object_ref(chosen)));
                });
            }
            act(&mut game, Action::Discard { card: chosen });
            settle(&mut game);
        }
        let (zone, opponent_life, count) = if prevented {
            (Zone::Hand, 17, 0)
        } else {
            (Zone::Exile, 20, 1)
        };
        assert_eq!(game.object_view(chosen).zone, zone);
        assert_eq!(
            (life(&game, player), life(&game, opponent)),
            (20, opponent_life)
        );
        assert_eq!(
            game.state.players[opponent.index()].cards_discarded_this_turn,
            count
        );
    }
}
