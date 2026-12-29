pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING.union(Keywords::FIRST_STRIKE),
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White; 2])),
            &[Instruction::grow(Subject::Source, 2, 0)],
        )
    }],
    ..CardRules::EMPTY
};
