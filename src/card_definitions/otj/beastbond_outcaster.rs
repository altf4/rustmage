pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                },
                1,
            ),
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::draw(1)],
    )],
    extras: &CardExtras {
        plot_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
