pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green; 2])),
        &[Instruction::Adapt(4)],
    )],
    ..CardRules::EMPTY
};
