pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::TAP
        },
        &[Instruction::ShuffleGraveyardIntoLibrary(
            PlayerSet::Controller,
        )],
    )],
    ..CardRules::EMPTY
};
