use super::*;

#[path = "../support/bfz_prevention.rs"]
mod prevention;

pub(super) fn exercise(audit: &mut Audit) {
    const CREATURE: CardRules = opener(2, 4);
    const SHIELD: CardRules = on_creature(&[Instruction::put_counters(
        Subject::Targets,
        CounterKind::Shield,
        1,
    )]);
    let mut t = Deal::new(&["Grizzly Bears", "Opt", "Consider", "Shock"])
        .rules("Grizzly Bears", &CREATURE)
        .rules("Opt", &prevention::FOCUS)
        .rules("Consider", &SHIELD)
        .rules("Shock", &prevention::COLORLESS_DAMAGE)
        .start(audit);
    let creature = t.id("Grizzly Bears");
    for name in ["Consider", "Opt", "Shock"] {
        t.cast(name, Some(Target::Card(creature)));
        t.pass();
    }
    assert_eq!(t.kind(), K::Replacement);
    assert!(t.game().legal_actions().iter().any(|action| matches!(
        action,
        Action::ChooseDamagePrevention {
            prevention: DamagePreventionKind::ShieldCounter,
            ..
        }
    )));
    t.pick(|action| {
        matches!(
            action,
            Action::ChooseDamagePrevention {
                prevention: DamagePreventionKind::ControlledCreaturesThisTurn(_),
                ..
            }
        )
    });
    assert_eq!(t.game().counter_count(creature, CounterKind::Shield), 1);
    assert_eq!(t.game().object_view(creature).damage, 0);
}

#[test]
fn a_shield_bound_to_two_permanents_replays_against_another_prevention() {
    const CREATURE: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE));
    const HOST: CardRules = CardRules {
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::ZERO,
            CREATURE,
            &[Instruction::PreventDamageToSourceFromTargetsThisTurn],
        )],
        ..opener(2, 4)
    };
    const DEALER: CardRules = CardRules {
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::ZERO,
            CREATURE,
            &[Instruction::damage(2)],
        )],
        ..opener(2, 4)
    };
    const SHIELD: CardRules = on_creature(&[Instruction::put_counters(
        Subject::Targets,
        CounterKind::Shield,
        1,
    )]);
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub", "Opt"])
        .rules("Grizzly Bears", &HOST)
        .rules("Bear Cub", &DEALER)
        .rules("Opt", &SHIELD)
        .start(&mut audit);
    let recipient = t.id("Grizzly Bears");
    t.cast("Opt", Some(Target::Card(recipient)));
    t.pass();
    for (source, target) in [("Grizzly Bears", "Bear Cub"), ("Bear Cub", "Grizzly Bears")] {
        t.announce_ability(source, 0);
        t.target_card(target);
        t.finish_payment();
        t.pass();
    }
    assert_eq!(t.kind(), K::Replacement);
    t.pick(|action| {
        matches!(
            action,
            Action::ChooseDamagePrevention {
                prevention: DamagePreventionKind::ControlledCreaturesThisTurn(_),
                ..
            }
        )
    });
    assert_eq!(t.game().counter_count(recipient, CounterKind::Shield), 1);
    assert_eq!(t.game().object_view(recipient).damage, 0);
    drop(t);
    audit.check(&[K::Targets, K::Replacement]);
}
