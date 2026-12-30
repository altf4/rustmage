pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        &[
            Instruction::create_tokens(Card::from_catalogue_id(5286), 1),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
