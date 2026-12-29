pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras::TRANSFORMING,
    triggers: &[
        TriggeredAbility::on_departure(
            DepartureRule::SELF_OR_YOUR_CREATURE_DIES,
            &[Instruction::gain_life(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::LifeGainedThisTurn, 3),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::TransformSource],
        ),
    ],
    ..CardRules::EMPTY
};
