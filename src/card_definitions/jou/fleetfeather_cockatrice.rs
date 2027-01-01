pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLASH
        .union(Keywords::FLYING)
        .union(Keywords::DEATHTOUCH),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            5,
            &[ChoiceColor::Green, ChoiceColor::Blue],
        )),
        &[Instruction::Monstrosity(AmountValue::Fixed(3))],
    )],
    ..CardRules::EMPTY
};
