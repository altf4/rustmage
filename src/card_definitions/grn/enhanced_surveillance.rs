pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OptionalAdditionalSurveilCards(2)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::ShuffleGraveyardIntoLibrary(
            PlayerSet::Controller,
        )],
    )],
    ..CardRules::EMPTY
};
