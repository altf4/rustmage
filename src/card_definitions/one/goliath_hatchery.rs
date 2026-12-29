pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(6681), 2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::OpponentPoisonCounters, 3),
                event: &TriggerCondition::YOUR_UPKEEP,
            },
            &[Instruction::DrawChosenCreatureToxic],
        ),
    ],
    ..CardRules::EMPTY
};
