//! A graveyard activation uses the opponent's current nonbasic land count.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const RETURN: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 0, 2, 0, 0, 0],
            generic: 4,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToBattlefieldWithCounter {
            tapped: false,
            counter: CounterKind::PlusOne,
        }],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Graveyard,
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        activation_generic_reductions: &[(
            0,
            ActivationGenericReduction::Stat {
                value: StatValue::AtLeast {
                    value: &StatValue::NonbasicLands(CastRelation::Opponent),
                    minimum: 4,
                },
                multiplier: 4,
            },
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn graveyard_discount_counts_four_nonbasics_under_actual_control_and_preserves_colored_cost() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &RETURN)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let card = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let action = Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    for _ in 0..3 {
        put(&mut game, opponent, "Evolving Wilds", Zone::Battlefield);
    }
    put(&mut game, opponent, "Swamp", Zone::Battlefield);
    let last = put(&mut game, player, "Evolving Wilds", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 2, 0, 0, 0];
    reject(&mut game, action.clone());
    let mut full = game.clone();
    full.state.players[player.index()].mana[5] = 4;
    act(&mut full, action.clone());
    pay(&mut full);
    assert_eq!(full.state.players[player.index()].mana, [0; 6]);
    game.record_control(game.object_ref(last), opponent, None);
    let mut missing_black = game.clone();
    missing_black.state.players[player.index()].mana = [0, 0, 1, 0, 0, 4];
    reject(&mut missing_black, action.clone());
    let mut phased = game.clone();
    phased.phase_out_batch(&[last]);
    reject(&mut phased, action.clone());
    act(&mut game, action);
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(card, CounterKind::PlusOne), 1);
}

#[test]
fn pauper_return_with_multiple_counters_uses_exact_graveyard_object() {
    const MULTIPLE: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        activated: &[ActivatedAbility {
            program: &[Instruction::ReturnSourceToBattlefieldWithCounters {
                tapped: true,
                counter: CounterKind::PlusOne,
                amount: 2,
            }],
            ..RETURN.activated[0]
        }],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &MULTIPLE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let card = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    act(
        &mut g,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut g);
    let mut changed = g.clone();
    changed.move_object(card, Zone::Exile);
    changed.move_object(card, Zone::Graveyard);
    settle(&mut changed);
    assert_eq!(changed.object_view(card).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Battlefield);
    assert!(g.object_view(card).tapped);
    assert_eq!(g.counter_count(card, CounterKind::PlusOne), 2);
    assert_eq!(stats(&g, card), (5, 5));
}
