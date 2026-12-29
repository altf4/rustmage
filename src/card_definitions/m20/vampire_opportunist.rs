pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::Black])),
        &[Instruction::lose_and_gain_life(2)],
    )],
    ..CardRules::EMPTY
};
