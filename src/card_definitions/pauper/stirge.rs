pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING.union(Keywords::CANT_BLOCK),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            life: 1,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
