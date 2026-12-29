pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue])),
        &[Instruction::Untap(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
