use super::*;

const EXERT: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackExertOncePerTurn { trigger: Some(0) }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackExerted,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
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
    let source = trial.game().object_ref(attacker);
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
        source
    );
    assert!(trial.game().observe(P1).attack_exert_choice.is_none());
    trial.act(Action::ChooseAttackExert { exert: true });
    assert_eq!(trial.kind(), K::AttackPayment);
    assert!(trial.game().observe(P0).exerted_this_turn.is_empty());
    trial.act(Action::AbortAttackPayment);
    assert_eq!(trial.kind(), K::Attackers);
    assert!(trial.game().observe(P0).exerted_this_turn.is_empty());
    assert!(trial.game().observe(P0).exertions.is_none());

    trial.act(Action::FinishAttackers);
    assert_eq!(trial.kind(), K::AttackExert);
    trial.act(Action::ChooseAttackExert { exert: true });
    trial.pick(|action| matches!(action, Action::ActivateMana { .. } | Action::TapMana { .. }));
    trial.pick(|action| matches!(action, Action::PayAttackCost { .. }));
    trial.until(K::Blockers);
    assert_eq!(trial.game().observe(P0).exerted_this_turn, [source]);
    assert_eq!(trial.game().observe(P1).exerted_this_turn, [source]);
    assert_eq!(
        trial.game().observe(P0).exertions.unwrap()[0].object,
        source
    );
}
