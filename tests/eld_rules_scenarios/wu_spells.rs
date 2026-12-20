//! A spell remains distinct from the physical card and any copies it produces.
use crate::eld::branch;
use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const COUNTER_MILL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[
            Instruction::Counter,
            Instruction::Mill(PlayerSet::TargetController, MillAmount::Fixed(3)),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn counter_then_mill_remembers_the_spell_controller_even_if_countering_fails() {
    let _guard = fixture_rules::activate(&[(Card::Shock, &COUNTER_MILL)]);
    let p = Player::P1;
    for (name, zone) in [
        ("Grizzly Bears", Zone::Graveyard),
        ("Hullbreaker Horror", Zone::Battlefield),
    ] {
        let mut g = scenario(p);
        let original = put(&mut g, p, name, Zone::Hand);
        let counter = put(&mut g, p.other(), "Shock", Zone::Hand);
        cast(&mut g, original, None);
        act(&mut g, Action::Pass);
        cast(&mut g, counter, Some(Target::Spell(original)));
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        settle(&mut g);
        assert_eq!(g.object_view(original).zone, zone);
        assert_eq!(g.state.players[p.index()].library.len(), 5);
        assert_eq!(g.state.players[p.other().index()].library.len(), 8);
    }
}

const COPY: Instruction = Instruction::CopyCapturedSpell {
    count: SpellCopyCount::One,
    retarget: true,
};
const HAND_ONLY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CastFromHand(&TriggerCondition::SelfCast),
        targets: TargetPlan::NONE,
        program: &[COPY, COPY],
    }],
    ..CardRules::EMPTY
};

#[test]
fn own_cast_checks_its_origin_before_queueing_a_copy_trigger() {
    let _guard = fixture_rules::activate(&[(Card::Shock, &HAND_ONLY)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    assert_eq!(g.state.stack.len(), 2);
    let mut countered = g.clone();
    assert!(countered.counter_stack_item(countered.state.stack[0].id, false));
    settle(&mut countered);
    assert_eq!(countered.state.players[p.index()].life, 22);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 23);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    g.grant_graveyard_permission(p, g.object_ref(spell), GraveyardCastKind::Cast);
    cast(&mut g, spell, None);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 24);
}
