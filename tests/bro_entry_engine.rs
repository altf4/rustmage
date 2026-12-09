use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const LAND: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsLegendaryCreatureOfColor(ChoiceColor::Green),
    ..CardRules::EMPTY
};
const OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersYou(
            EntryPredicate::CreaturePowerEqualsToughness,
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn tapped_land_checks_all_characteristics_on_one_controlled_permanent() {
    let _rules = fixture_rules::activate(&[(Card::Island, &LAND)]);
    for (legend, controller, tapped) in [
        ("Thrun, Breaker of Silence", Player::P0, false),
        ("Thrun, Breaker of Silence", Player::P1, true),
        ("Fblthp, Lost on the Range", Player::P0, true),
    ] {
        let p = Player::P0;
        let mut game = scenario(p);
        put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        put(&mut game, controller, legend, Zone::Battlefield);
        let land = put(&mut game, p, "Island", Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        assert_eq!(
            game.object_view(land).tapped,
            tapped,
            "{legend}, {controller:?}"
        );
    }
}

#[test]
fn entry_predicate_compares_both_effective_stats_of_a_creature() {
    let candy = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(candy, &OBSERVER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    spawn(&mut game, p, candy, Zone::Battlefield);
    for (name, expected_life) in [("Goblin Piker", 20), ("Grizzly Bears", 21)] {
        let entrant = put(&mut game, p, name, Zone::Hand);
        cast(&mut game, entrant, None);
        for _ in 0..12 {
            if game.state.pending == Pending::Priority && game.state.stack.is_empty() {
                break;
            }
            choose(&mut game, |a| {
                matches!(a, Action::PutTrigger { .. } | Action::Pass)
            });
        }
        assert_eq!(game.state.players[p.index()].life, expected_life);
    }
}
