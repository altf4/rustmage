pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green])),
        &[Instruction::double_stats(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
