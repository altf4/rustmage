pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 2,
            ..ActivationCost::ZERO
        },
        &[Instruction::surveil(2)],
    )],
    ..CardRules::EMPTY
};
