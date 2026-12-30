pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::SpellsCastThisTurn, 2),
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::draw(1)],
    )],
    extras: &CardExtras {
        plot_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
