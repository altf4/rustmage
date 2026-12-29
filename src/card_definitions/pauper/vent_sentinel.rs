pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
        },
        one(TargetRule::Union(&[
            TargetRule::PLAYER,
            TargetRule::PLANESWALKER,
        ])),
        &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::ControlledCreatureKeywordCount(Keywords::DEFENDER),
        ))],
    )],
    ..CardRules::EMPTY
};
