const PERMANENT_CARDS: StatValue =
    StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::gain_life(3)]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(PERMANENT_CARDS, 6),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::TransformSource],
        ),
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
