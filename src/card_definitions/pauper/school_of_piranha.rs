pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::MayPayMana {
                cost: ManaCost::with_symbols(1, &[ChoiceColor::Blue]),
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::SacrificeSource,
        ],
    )],
    ..CardRules::EMPTY
};
