pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::White])),
        &[Instruction::gain_life(2)],
    )],
    ..CardRules::EMPTY
};
