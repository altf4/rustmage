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
