pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_most(
                StatValue::TappedCount(CountFilter::controlled(LAND_KIND)),
                0,
            ),
        },
        &[Instruction::draw(1)],
    )],
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 1,
            cost: ManaCost::with_symbols(2, &[ChoiceColor::Green; 2]),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
