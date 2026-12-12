use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GRANT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreatureFlashAndEntryCounterUntilNextTurn],
    ),
    ..CardRules::EMPTY
};
#[test]
fn creature_flash_and_additional_counters_outlast_cleanup_and_stack_until_the_next_own_turn() {
    let _r = fixture_rules::activate(&[(Card::Shock, &GRANT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    for _ in 0..2 {
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, spell, None);
        settle(&mut g);
        g.move_object(spell, Zone::Exile);
    }
    let a = put(&mut g, p, "Forest", Zone::Battlefield);
    let b = put(&mut g, p, "Forest", Zone::Battlefield);
    g.finish_cleanup();
    assert_eq!(g.state.active, p.other());
    g.begin_step(Step::Main1);
    act(&mut g, Action::Pass);
    act(&mut g, Action::TapMana { card: a });
    act(&mut g, Action::TapMana { card: b });
    let creature = put(&mut g, p, "Bear Cub", Zone::Hand);
    cast(&mut g, creature, None);
    settle(&mut g);
    assert_eq!(g.counter_count(creature, CounterKind::PlusOne), 2);
    let theirs = put(&mut g, p.other(), "Bear Cub", Zone::Hand);
    let movement = g.entry_move(theirs, Zone::Battlefield, false);
    g.stage_entries(vec![movement], None);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.counter_count(theirs, CounterKind::PlusOne), 0);
    g.finish_cleanup();
    assert_eq!(g.state.active, p);
    g.begin_step(Step::Main1);
    let creature = put(&mut g, p, "Bear Cub", Zone::Hand);
    act(&mut g, Action::TapMana { card: a });
    act(&mut g, Action::TapMana { card: b });
    cast(&mut g, creature, None);
    settle(&mut g);
    assert_eq!(g.counter_count(creature, CounterKind::PlusOne), 0);
}
