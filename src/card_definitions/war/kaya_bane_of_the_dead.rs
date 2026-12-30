pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::loyalty(
        -3,
        one(TargetRule::CREATURE),
        &[Instruction::EXILE],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::IgnoreOpposingHexproof],
    }],
    extras: &CardExtras {
        starting_loyalty: 7,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
