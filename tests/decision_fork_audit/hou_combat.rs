use super::*;

const EXERT: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackExert { trigger: Some(0) }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackExerted,
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Source,
            power: 2,
            toughness: 0,
        }],
    }],
    ..opener(2, 3)
};

const TAX: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackControllerOrPlaneswalkerTax {
            amount: 1,
            condition: StatValue::Fixed(1),
        }],
    }],
    ..opener(2, 2)
};

pub(super) fn exercise(audit: &mut Audit) {
    let mut trial = Deal::new(&["Grizzly Bears"])
        .other(&[STARTER, "Hill Giant"])
        .rules("Grizzly Bears", &EXERT)
        .rules("Hill Giant", &TAX)
        .begin(audit);
    trial.open();
    trial.until(K::Attackers);
    let attacker = trial.id("Grizzly Bears");
    trial.act(Action::Attack { card: attacker });
    trial.act(Action::FinishAttackers);
    assert_eq!(trial.kind(), K::AttackExert);
    assert_eq!(
        trial
            .game()
            .observe(P0)
            .attack_exert_choice
            .unwrap()
            .attacker,
        trial.game().object_ref(attacker)
    );
    assert!(trial.game().observe(P1).attack_exert_choice.is_none());
    trial.act(Action::ChooseAttackExert { exert: true });
    assert_eq!(trial.kind(), K::AttackPayment);
    assert!(trial.game().observe(P0).exertions.is_none());
    trial.act(Action::AbortAttackPayment);
    assert_eq!(trial.kind(), K::Attackers);
    assert!(!trial.game().object_view(attacker).tapped);
    assert!(trial.game().observe(P0).exertions.is_none());

    trial.act(Action::FinishAttackers);
    trial.act(Action::ChooseAttackExert { exert: true });
    trial.pick(|action| matches!(action, Action::ActivateMana { .. } | Action::TapMana { .. }));
    trial.pick(|action| matches!(action, Action::PayAttackCost { .. }));
    trial.until(K::Blockers);
    assert_eq!(
        trial.game().observe(P0).exertions.unwrap()[0].object,
        trial.game().object_ref(attacker)
    );
    assert_eq!(trial.game().object_view(attacker).power, 4);
}
