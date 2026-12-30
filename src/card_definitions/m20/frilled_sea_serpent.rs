pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Blue; 2])),
        &[Instruction::cannot_be_blocked(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
