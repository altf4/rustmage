pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::OpponentControlsMoreLands, 1),
                event: &TriggerCondition::SelfEnters,
            },
            &[Instruction::create_tokens(Card(5238), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::LANDFALL,
            &[Instruction::grow(Subject::Source, 1, 0)],
        ),
    ],
    ..CardRules::EMPTY
};
