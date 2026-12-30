pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
                ..ActivationCost::ZERO
            },
            &[Instruction::grow(Subject::Source, 2, 1)],
        )
    }],
    ..CardRules::EMPTY
};
