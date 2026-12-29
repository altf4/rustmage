pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
        },
        &[
            Instruction::draw(1),
            Instruction::create_tokens(Card(5302), 1),
        ],
    )],
    keywords: Keywords::HASTE.union(Keywords::FIRST_STRIKE),
    ..CardRules::EMPTY
};
