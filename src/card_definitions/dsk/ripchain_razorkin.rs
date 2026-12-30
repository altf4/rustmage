pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
        },
        &[Instruction::draw(1)],
    )],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
