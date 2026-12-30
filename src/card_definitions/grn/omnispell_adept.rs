pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
        &[Instruction::CastFilteredHandFree(
            CastFilter::InstantSorcery,
        )],
    )],
    ..CardRules::EMPTY
};
