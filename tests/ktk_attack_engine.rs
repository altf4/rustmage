use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn a_creature_entering_attacking_after_no_declarations_still_gets_blockers() {
    const BLINK: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::BlinkAttacking],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &BLINK)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let creature = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Opt", Zone::Hand);
    put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.state.step = Step::BeginCombat;
    pass_pair(&mut g);
    act(&mut g, Action::FinishAttackers);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    cast(&mut g, spell, Some(Target::Card(creature)));
    settle(&mut g);
    assert_eq!(g.state.attackers.len(), 1);
    assert!(!g.state.players[p.index()].attacked_this_turn);
    pass_pair(&mut g);
    assert_eq!(g.state.step, Step::Blockers);
    assert_eq!(g.state.pending, Pending::Blockers);
}
