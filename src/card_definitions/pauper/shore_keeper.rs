pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(7, &[ChoiceColor::Blue]))
        },
        &[Instruction::draw(3)],
    )],
    ..CardRules::EMPTY
};
