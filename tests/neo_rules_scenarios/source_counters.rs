use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::engine::replacements::TokenGroupView;
use rustmage_core::{cards::*, engine::*};

const DRAW_AND_CREATE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            tap: true,
            remove: Some((Some(CounterKind::Charge), 1)),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::draw(1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Charge),
                minimum: 1,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::CreateTokenBatch(&[
                TokenGroupView {
                    token: Card::DrakeToken,
                    amount: 1,
                    tapped: false,
                },
                TokenGroupView {
                    token: Card::from_catalogue_id(5254),
                    amount: 1,
                    tapped: false,
                },
            ]),
        ],
    }],
    ..CardRules::EMPTY
};
const INHERIT_COUNTERS: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDiesWithCounters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::PutSavedCounters {
            from: TriggerObject::Event,
            subject: Subject::Targets,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_counter_cost_then_a_draw_use_the_sources_live_or_last_charge_count() {
    let player = Player::P0;
    let vehicle = Card::from_name("Broadcast Rambler").unwrap();
    let _rules = fixture_rules::activate(&[(vehicle, &DRAW_AND_CREATE)]);
    let mut initial = scenario(player);
    let source = spawn(&mut initial, player, vehicle, Zone::Battlefield);
    initial.add_counter(source, CounterKind::Charge, 2);
    let receipt = Counters::of(CounterKind::Charge, 1);
    act(
        &mut initial,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: receipt.clone(),
        },
    );
    pay(&mut initial);
    assert_eq!(initial.counter_count(source, CounterKind::Charge), 1);
    let draws = initial.state.players[player.index()].cards_drawn_this_turn;
    for (remove_last, leave) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut game = initial.clone();
        if remove_last {
            game.pay_counters(source, &receipt);
        }
        if leave {
            game.move_object(source, Zone::Hand);
            game.move_object(source, Zone::Battlefield);
            game.add_counter(source, CounterKind::Charge, 3);
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            draws + 1
        );
        let tokens = game
            .state
            .objects
            .iter()
            .filter(|object| object.zone == Zone::Battlefield && object.is_token())
            .count();
        assert_eq!(tokens, if remove_last { 2 } else { 0 });
    }
}

#[test]
fn a_dies_trigger_transfers_the_entire_departure_counter_snapshot() {
    let player = Player::P0;
    let creature = Card::from_name("Combat Courier").unwrap();
    let _rules = fixture_rules::activate(&[(creature, &INHERIT_COUNTERS)]);
    let mut initial = scenario(player);
    let source = spawn(&mut initial, player, creature, Zone::Battlefield);
    let bearer = put(&mut initial, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut initial, player.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut initial, player, "Murder", Zone::Hand);
    for counted in [false, true] {
        let mut game = initial.clone();
        if counted {
            game.add_counter(source, CounterKind::PlusOne, 2);
            game.add_counter(source, CounterKind::Charge, 3);
        }
        cast(&mut game, spell, Some(Target::Card(source)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        if counted {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(enemy),
                },
            );
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(bearer),
                },
            );
            game.move_object(source, Zone::Battlefield);
            game.add_counter(source, CounterKind::Stun, 1);
        }
        settle(&mut game);
        assert_eq!(
            game.counter_count(bearer, CounterKind::PlusOne),
            if counted { 2 } else { 0 }
        );
        assert_eq!(
            game.counter_count(bearer, CounterKind::Charge),
            if counted { 3 } else { 0 }
        );
        assert_eq!(game.counter_count(bearer, CounterKind::Stun), 0);
    }
}
