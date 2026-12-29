pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(7, &[ChoiceColor::White])),
        &[Instruction::gain_life(5)],
    )],
    ..CardRules::EMPTY
};
