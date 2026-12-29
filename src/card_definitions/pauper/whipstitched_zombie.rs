pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::MayPayMana {
                cost: ManaCost::with_symbols(0, &[ChoiceColor::Black]),
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::SacrificeSource,
        ],
    )],
    ..CardRules::EMPTY
};
