use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const CADET: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(
            &TriggerCondition::CounterBatchOnControlledSubtype {
                kind: CounterKind::PlusOne,
                subtype: "Bear",
            },
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const GROW: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
            amount: 2,
        }],
    ),
    ..CardRules::EMPTY
};
#[test]
fn opponent_placement_triggers_for_the_controlled_subtype_and_records_the_exact_placer() {
    let p = Player::P0;
    let other = p.other();
    let _r = fixture_rules::activate(&[
        (Card::from_name("Hill Giant").unwrap(), &CADET),
        (Card::from_name("Shock").unwrap(), &GROW),
    ]);
    let mut g = scenario(other);
    let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let life = g.state.players[p.index()].life;
    for expected in [life + 1, life + 1] {
        let spell = put(&mut g, other, "Shock", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(bear)));
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, expected);
    }
    let reference = g.object_ref(source);
    assert_eq!(
        g.stat_value(StatValue::PlacedPlusOneOnCreatureThisTurn, reference, p),
        0
    );
    assert_eq!(
        g.stat_value(StatValue::PlacedPlusOneOnCreatureThisTurn, reference, other),
        1
    );
}
#[test]
fn two_distinct_placements_on_changing_types_do_not_conflate_kind_and_creature_status() {
    let p = Player::P0;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Forest", Zone::Battlefield);
    let object = g.object_ref(id);
    let value = StatValue::PlacedPlusOneOnCreatureThisTurn;
    counter_placement_history::record(
        &mut g.state.counter_placement_history,
        object,
        p,
        true,
        false,
        false,
    );
    counter_placement_history::record(
        &mut g.state.counter_placement_history,
        object,
        p,
        false,
        false,
        true,
    );
    assert_eq!(g.stat_value(value, object, p), 0);
    let snapshot = g.snapshot();
    counter_placement_history::record(
        &mut g.state.counter_placement_history,
        object,
        p,
        true,
        false,
        true,
    );
    assert_eq!(g.stat_value(value, object, p), 1);
    g.restore(&snapshot).unwrap();
    assert_eq!(g.stat_value(value, object, p), 0);
}
