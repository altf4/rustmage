pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::Blue]))
        },
        &[Instruction::draw(3)],
    )],
    ..CardRules::EMPTY
};
