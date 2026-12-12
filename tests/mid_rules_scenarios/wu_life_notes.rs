use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const NOTE: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        note_controller_life_as_enters: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::DrawIfLifeAtLeastSourceNote,
            Instruction::NoteControllerLife,
        ],
    }],
    ..CardRules::EMPTY
};
#[test]
fn independent_life_notes_are_public_and_follow_the_exact_incarnation() {
    let enchantment = Card::from_name("Leyline of Hope").unwrap();
    let _rules = fixture_rules::activate(&[(enchantment, &NOTE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let starting = g.state.players[p.index()].life;
    let first = spawn(&mut g, p, enchantment, Zone::Hand);
    cast(&mut g, first, None);
    settle(&mut g);
    let old = g.object_ref(first);
    assert_eq!(g.source_life_note(old), Some(starting));
    g.lose_life(p, 3);
    let second = spawn(&mut g, p, enchantment, Zone::Hand);
    cast(&mut g, second, None);
    settle(&mut g);
    assert_eq!(g.source_life_note(g.object_ref(second)), Some(starting - 3));
    assert_eq!(g.observe(p).noted_life, g.observe(p.other()).noted_life);
    for _ in 0..3 {
        put(&mut g, p, "Forest", Zone::Library);
    }
    let draws = g.state.players[p.index()].cards_drawn_this_turn;
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, draws + 1);
    assert_eq!(g.source_life_note(old), Some(starting - 3));
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    let snap = g.snapshot();
    g.move_object(first, Zone::Hand);
    g.gain_life(p, 1);
    g.move_object(first, Zone::Battlefield);
    let new = g.object_ref(first);
    assert_ne!(old, new);
    assert_eq!(g.source_life_note(new), Some(starting - 2));
    g.lose_life(p, 1);
    settle(&mut g);
    assert_eq!(g.source_life_note(new), Some(starting - 2));
    assert_eq!(g.source_life_note(old), None);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, draws + 3);
    g.restore(&snap).unwrap();
    assert_eq!(g.source_life_note(old), Some(starting - 3));
}
