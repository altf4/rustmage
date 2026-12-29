pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HASTE,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red]))
        },
        one(TargetRule::CREATURE),
        &[Instruction::damage(4)],
    )],
    ..CardRules::EMPTY
};
