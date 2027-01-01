//! Independent and repeated temporary grants to an arbitrary target group.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const ATTACK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[Instruction::GrantTargetTriggerUntilEndOfTurn(0)],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
const FIGHT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[Instruction::GrantTargetActivationUntilEndOfTurn(0)],
    ),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::OTHER_CREATURE),
        &[Instruction::FightSource],
    )],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
fn spell() -> Card {
    Card::from_name("Opt").unwrap()
}

#[test]
fn two_spells_give_independent_attack_triggers_only_to_declared_attackers() {
    let _scope = fixture_rules::activate(&[(spell(), &ATTACK)]);
    let mut g = scenario(P);
    let a = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    for targets in [
        vec![Target::Card(a), Target::Card(b), Target::Card(idle)],
        vec![Target::Card(a)],
    ] {
        let spell = spawn(&mut g, P, spell(), Zone::Hand);
        announce(&mut g, spell, &targets);
        settle(&mut g);
    }
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in [a, b] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    while g
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PutTrigger { .. }))
    {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 23);
}
#[test]
fn a_granted_fight_taps_its_own_recipient_and_cannot_target_itself() {
    let _scope = fixture_rules::activate(&[(spell(), &FIGHT)]);
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let opponent = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut g, P, spell(), Zone::Hand);
    announce(&mut g, spell, &[Target::Card(bear), Target::Card(giant)]);
    settle(&mut g);
    let source = g.object_ref(giant);
    choose(
        &mut g,
        |action| matches!(action,Action::AnnounceSelfGrantedAbility{source:id,..} if *id==source),
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(giant),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(opponent),
        },
    );
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    settle(&mut g);
    assert!(!g.on_battlefield(opponent));
    assert_eq!(g.state.objects[giant as usize].damage, 2);
    assert!(g.object_view(giant).tapped);
    assert!(!g.object_view(bear).tapped);
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert!(
        g.state
            .self_granted_abilities
            .as_ref()
            .is_none_or(|rows| rows.is_empty())
    );
}

#[test]
fn trigger_dispatch_shares_declaration_and_ability_indexes_over_a_large_army() {
    let _scope = fixture_rules::activate(&[(spell(), &ATTACK)]);
    for n in [40, 171] {
        let mut g = scenario(P);
        let spell = spawn(&mut g, P, spell(), Zone::Hand);
        announce(&mut g, spell, &[]);
        let item = g.state.stack[0].clone();
        let recipients = (0..n)
            .map(|_| put(&mut g, P, "Grizzly Bears", Zone::Battlefield))
            .collect::<Vec<_>>();
        g.grant_temporary_ability_to(&item, 0, &recipients);
        let attacks = recipients
            .iter()
            .rev()
            .map(|&card| AttackDeclaration {
                card,
                defender: Some(CombatDefender::Player(Q)),
                blocked: false,
            })
            .collect::<Vec<_>>();
        for width in [0, n / 2, n] {
            let mut child = g.clone();
            child.state.attackers = (&attacks[..width]).into();
            Game::limit_next_legality_check(200 * g.state.objects.len());
            g.check_work(|| child.temporary_attack_triggers(P, &attacks[..width]))
                .expect("dispatch must share one ability evaluation");
            assert_eq!(child.state.pending_triggers.len(), width);
        }
    }
}

#[test]
fn many_attack_grants_on_one_creature_check_each_exact_origin_once() {
    let _scope = fixture_rules::activate(&[(spell(), &ATTACK)]);
    for n in [40, 171] {
        let mut g = scenario(P);
        let spell = spawn(&mut g, P, spell(), Zone::Hand);
        announce(&mut g, spell, &[]);
        let item = g.state.stack[0].clone();
        let card = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, Q, "Air Elemental", Zone::Battlefield);
        g.remove_abilities_exact(
            &[g.object_ref(other)],
            g.object_ref(card),
            P,
            AnimationDuration::EndOfTurn,
        );
        for _ in 0..n {
            g.grant_temporary_ability_to(&item, 0, &[card]);
        }
        let attack = AttackDeclaration {
            card,
            defender: Some(CombatDefender::Player(Q)),
            blocked: false,
        };
        g.state.attackers.push(attack.clone());
        let mut child = g.clone();
        Game::limit_next_legality_check(200 * g.state.objects.len() + 100 * n);
        g.check_work(|| child.temporary_attack_triggers(P, &[attack]))
            .expect("repeated grants must share the attacker's frozen grant slots");
        assert_eq!(child.state.pending_triggers.len(), n);
    }
}
