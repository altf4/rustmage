pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White]))
        },
        &[Instruction::grow(Subject::Source, 1, 2)],
    )],
    ..CardRules::EMPTY
};
