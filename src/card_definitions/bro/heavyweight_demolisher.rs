pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 6),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::MayPayMana {
                cost: generic(3),
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::Tap(Subject::Source),
        ],
    )],
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        6,
        &[ChoiceColor::Red; 2],
    ))],
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
