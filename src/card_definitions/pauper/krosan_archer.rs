pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::REACH,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green]))
        },
        &[Instruction::grow(Subject::Source, 0, 2)],
    )],
    ..CardRules::EMPTY
};
