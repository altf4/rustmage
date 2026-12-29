pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::mill(PlayerSet::Controller, 1),
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
                    3,
                ),
                skip: 1,
            },
            Instruction::TransformSource,
        ],
    )],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
