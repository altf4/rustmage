pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::OpponentLifeLostLessThan(8),
            event: &TriggerCondition::ControlledCreatureCombatDamageOpponentCohort,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLifeScaled(
            PlayerSet::EventPlayer,
            AmountValue::OpponentLifeLossShortfall(8),
        )],
    }],
    ..CardRules::EMPTY
};
