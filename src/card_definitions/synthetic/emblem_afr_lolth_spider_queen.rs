pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::OpponentLifeLostLessThan(8),
            event: &TriggerCondition::YOUR_CREATURES_COMBAT_DAMAGE_TO_OPPONENT_ONCE,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(
            PlayerSet::EventPlayer,
            AmountValue::OpponentLifeLossShortfall(8),
        )],
    }],
    ..CardRules::EMPTY
};
