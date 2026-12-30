pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            guard: StepGuard::at_least(
                StatValue::Sum(&[
                    StatValue::HasColor {
                        filter: CountFilter::controlled(0),
                        color: ChoiceColor::Blue,
                    },
                    StatValue::HasColor {
                        filter: CountFilter::controlled(0),
                        color: ChoiceColor::Red,
                    },
                ]),
                1,
            ),
        },
        &Instruction::may_discard_to_draw(1, 1),
    )],
    ..CardRules::EMPTY
};
