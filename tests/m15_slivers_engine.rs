//! Controlled creatures of a subtype as targets and recipients of entry abilities.
//! Goblins provide both creature and noncreature Kindred fixtures.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn order(g: &mut Game) {
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(g, |a| matches!(a, Action::PutTrigger { .. }));
    }
}

const TAX: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OpponentTargetsControlledCreatureOfSubtype("Goblin"),
        &[Instruction::counter_unless_pay::<2>(
            CounterSubject::RelatedAbilityController,
        )],
    )],
    ..CardRules::EMPTY
};

const TWO_TARGETS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[TargetSpec::one(TargetRule::PERMANENT); 2]),
        &[Instruction::gain_life(1)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn opposing_target_acquisitions_count_distinct_matching_creatures_for_each_observer() {
    let observer = Card::from_name("Goblin Piker").unwrap();
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &TAX), (spell, &TWO_TARGETS)]);
    let p = Player::P0;
    let q = p.other();
    for (caster, distinct, second_name, expected) in [
        (q, true, "Universal Automaton", 4),
        (q, true, "Boggart Mischief", 2),
        (q, true, "Hill Giant", 2),
        (q, false, "Goblin Assailant", 2),
        (p, true, "Goblin Assailant", 0),
    ] {
        let mut g = scenario(caster);
        let first = spawn(&mut g, p, observer, Zone::Battlefield);
        spawn(&mut g, p, observer, Zone::Battlefield);
        let second = if distinct {
            put(&mut g, p, second_name, Zone::Battlefield)
        } else {
            first
        };
        let card = spawn(&mut g, caster, spell, Zone::Hand);
        announce(&mut g, card, &[Target::Card(first), Target::Card(second)]);
        order(&mut g);
        assert_eq!(g.state.stack.len(), expected + 1);
        let original = g.state.stack[0].id;
        assert!(
            g.state.stack.iter().skip(1).all(
                |packet| packet.related_stack.unwrap().id == original && packet.controller == p
            )
        );
        if expected > 0 {
            g.move_object(first, Zone::Exile);
        }
        for _ in 0..expected {
            pass_pair(&mut g);
            assert_eq!(g.actor(), Some(caster));
            reject(
                &mut g,
                Action::PayResolutionMana {
                    payment: [0, 0, 0, 0, 0, 1],
                },
            );
            choose(&mut g, |action| {
                matches!(action, Action::PayResolutionMana { .. })
            });
        }
        settle(&mut g);
        let all_targets_gone = expected > 0 && !distinct;
        assert_eq!(
            g.state.players[caster.index()].life,
            if all_targets_gone { 20 } else { 21 }
        );
    }
}

#[test]
fn subtype_target_observer_counters_an_ability_and_charges_its_current_controller() {
    let observer = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &TAX)]);
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(q);
    let source = spawn(&mut g, p, observer, Zone::Battlefield);
    let recipient = put(&mut g, p, "Goblin Assailant", Zone::Battlefield);
    let pinger = put(&mut g, q, "Prodigal Pyromancer", Zone::Battlefield);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: pinger,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.state.stack.len(), 2);
    assert_eq!(
        g.state.stack[1].related_stack.unwrap().id,
        g.state.stack[0].id
    );
    g.move_object(source, Zone::Graveyard);
    let mut changed = g.clone();
    changed.state.stack[0].controller = p;
    pass_pair(&mut changed);
    assert_eq!(changed.actor(), Some(p));
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(q));
    act(&mut g, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(g.object_view(recipient).damage, 0);
}

#[test]
fn copied_spells_trigger_only_on_final_target_bindings_and_keep_their_own_stack_link() {
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: true,
                exceptions: CopyExceptions::NONE,
            }],
        ),
        ..CardRules::EMPTY
    };
    let observer = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &TAX), (Card::Shock, &COPY)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(q);
    let recipient = spawn(&mut g, p, observer, Zone::Battlefield);
    let other = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, q, "Giant Growth", Zone::Hand);
    let copier = spawn(&mut g, q, Card::Shock, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(other)));
    cast(&mut g, copier, Some(Target::Spell(spell)));
    pass_pair(&mut g);
    let before = g.snapshot();
    act(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(recipient),
        },
    );
    assert!(g.state.pending_triggers.is_empty());
    let mut final_target = g.clone();
    act(&mut final_target, Action::FinishStackTargets);
    assert_eq!(final_target.state.stack.len(), 3);
    assert_eq!(
        final_target.state.stack[2].related_stack.unwrap().id,
        final_target.state.stack[1].id
    );
    pass_pair(&mut final_target);
    act(&mut final_target, Action::DeclineResolutionMana);
    settle(&mut final_target);
    assert_eq!(stats(&final_target, recipient), (2, 2));
    assert_eq!(stats(&final_target, other), (6, 6));
    g.restore(&before).unwrap();
    act(&mut g, Action::FinishStackTargets);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(stats(&g, other), (9, 9));
}
