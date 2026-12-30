use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const COUNTERS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PutControlledPermanentCounterBatch {
            all: &[
                (
                    ControlledPermanentFilter {
                        all_kinds: 1,
                        ..ControlledPermanentFilter::ANY
                    },
                    CounterKind::PlusOne,
                    1,
                ),
                (
                    ControlledPermanentFilter {
                        all_kinds: 64,
                        ..ControlledPermanentFilter::ANY
                    },
                    CounterKind::Loyalty,
                    1,
                ),
            ],
            other: &[],
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn one_counter_event_keeps_both_kinds_on_an_animated_planeswalker() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &COUNTERS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let other = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let walker = put(
        &mut game,
        player,
        "Jace, the Perfected Mind",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 3);
    game.change_object_form(
        game.object_ref(walker),
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((4, 4)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        characteristic_layers::AnimationTypeMode::AddCreature,
    );
    assert_eq!(game.object_view(walker).kinds & 65, 65);
    for _ in 0..2 {
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
    }

    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.counter_count(own, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
    let action = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::ChooseReplacement { .. }))
        .unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    while game.state.resolving.is_some() {
        choose(&mut game, |action| {
            matches!(action, Action::ChooseReplacement { .. })
        });
    }
    assert_eq!(game.counter_count(own, CounterKind::PlusOne), 4);
    assert_eq!(game.counter_count(walker, CounterKind::PlusOne), 4);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 7);
    assert_eq!(game.counter_count(own, CounterKind::Loyalty), 0);
    assert_eq!(game.counter_count(other, CounterKind::PlusOne), 0);
}
