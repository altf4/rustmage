pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::OpponentPoisonCounters, 3),
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(
                    SacrificeFilter::ARTIFACT_OR_CREATURE,
                )),
                ..ActivationCost::ZERO
            },
            &[Instruction::draw(1)],
        )
    }],
    ..CardRules::EMPTY
};
