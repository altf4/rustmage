pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
        },
        one(TargetRule::PLAYER),
        &[Instruction::Mill(
            PlayerSet::Targeted,
            MillAmount::Amount(AmountValue::Stat(
                StatValue::ControlledCreatureKeywordCount(Keywords::DEFENDER),
            )),
        )],
    )],
    ..CardRules::EMPTY
};
