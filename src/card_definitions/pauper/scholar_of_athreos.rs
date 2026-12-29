pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
        &[Instruction::DrainOpponents(1)],
    )],
    ..CardRules::EMPTY
};
