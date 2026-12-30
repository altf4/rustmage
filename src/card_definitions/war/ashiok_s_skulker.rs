pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        &[Instruction::cannot_be_blocked(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
