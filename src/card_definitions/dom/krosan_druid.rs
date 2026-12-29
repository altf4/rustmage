pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfKicked,
        &[Instruction::gain_life(10)],
    )],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Green])),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
