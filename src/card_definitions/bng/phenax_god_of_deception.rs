pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 7),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
                colors: colors::BLUE | colors::BLACK,
                minimum: 7,
            }],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledCreatureActivation(0)],
        },
    ],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::PLAYER),
        &[Instruction::Mill(
            PlayerSet::Targeted,
            MillAmount::Amount(AmountValue::SourceToughness),
        )],
    )],
    ..CardRules::EMPTY
};
