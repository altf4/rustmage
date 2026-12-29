pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::CreatureDied,
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::create_tokens(Card(5305), 1)],
    )],
    extras: &CardExtras {
        plot_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
