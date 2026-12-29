pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(
                StatValue::HasColor {
                    filter: CountFilter::controlled(0),
                    color: ChoiceColor::Green,
                },
                1,
            ),
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
