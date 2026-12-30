pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        disturb_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::White])),
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
