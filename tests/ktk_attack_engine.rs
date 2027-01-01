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

const RETURN: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacks,
            &[Instruction::ExileSourceUntilNextTurnAttackers { ability: 1 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ReturnDelayedExilesAttacking],
        ),
    ],
    ..CardRules::EMPTY
};

fn attack_and_exile(g: &mut Game, owner: Player) -> CardId {
    let id = spawn(g, owner, Card::GrizzlyBears, Zone::Battlefield);
    if owner != g.state.active {
        g.change_controller(g.object_ref(id), g.state.active);
    }
    g.state.step = Step::BeginCombat;
    pass_pair(g);
    act(g, Action::Attack { card: id });
    act(g, Action::FinishAttackers);
    settle(g);
    assert_eq!(g.object_view(id).zone, Zone::Exile);
    assert!(g.state.players[g.state.active.index()].attacked_this_turn);
    assert!(g.state.attackers.is_empty());
    id
}

fn finish_turn(g: &mut Game) {
    g.state.step = Step::End;
    g.give_priority();
    pass_pair(g);
}

#[test]
fn attacker_returns_only_after_declarations_on_its_controllers_next_actual_turn() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RETURN)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let id = attack_and_exile(&mut g, p.other());
        // A second combat this turn cannot trigger the delayed return.
        g.state.step = Step::BeginCombat;
        pass_pair(&mut g);
        act(&mut g, Action::FinishAttackers);
        assert!(g.state.stack.is_empty());
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        g.add_extra_turn(p, false);
        finish_turn(&mut g);
        assert_eq!(g.state.active, p);
        let mut stale = g.clone();
        stale.move_object(id, Zone::Hand);
        stale.move_object(id, Zone::Exile);
        for (game, returns) in [(&mut g, true), (&mut stale, false)] {
            game.state.step = Step::BeginCombat;
            pass_pair(game);
            assert!(game.state.stack.is_empty());
            act(game, Action::FinishAttackers);
            assert_eq!(game.state.stack.len(), 1);
            assert_eq!(game.object_view(id).zone, Zone::Exile);
            settle(game);
            assert_eq!(game.state.attackers.len(), usize::from(returns));
            assert!(!game.state.players[p.index()].attacked_this_turn);
            assert!(game.state.attacked_this_turn.is_empty());
            if returns {
                assert_eq!(game.object_view(id).controller, p);
                assert_eq!(game.object_view(id).owner, p.other());
                assert!(game.object_view(id).tapped);
                assert_eq!(
                    game.state.attackers[0].defender,
                    Some(CombatDefender::Player(p.other()))
                );
                pass_pair(game);
                assert_eq!(game.state.pending, Pending::Blockers);
            } else {
                assert_eq!(game.object_view(id).zone, Zone::Exile);
            }
        }
    }
}

#[test]
fn missed_combat_expires_at_the_end_of_the_specified_turn() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RETURN)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let id = attack_and_exile(&mut g, p);
    finish_turn(&mut g);
    // Opposing combat does not consume the delayed ability.
    g.state.step = Step::BeginCombat;
    pass_pair(&mut g);
    act(&mut g, Action::FinishAttackers);
    assert!(g.state.stack.is_empty());
    finish_turn(&mut g);
    assert_eq!(g.state.active, p);
    assert_eq!(
        g.state.linked_choices.as_ref().unwrap().delayed_steps.len(),
        1
    );
    finish_turn(&mut g);
    finish_turn(&mut g);
    g.state.step = Step::BeginCombat;
    pass_pair(&mut g);
    act(&mut g, Action::FinishAttackers);
    assert!(g.state.stack.is_empty());
    assert_eq!(g.object_view(id).zone, Zone::Exile);
}
