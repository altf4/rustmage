pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCreatureActivationReduction(
            1,
        )],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(1),
                filter: SacrificeFilter {
                    subtype: Some("Zombie"),
                    ..SacrificeFilter::CREATURE
                },
            }),
            ..ActivationCost::ZERO
        },
        one(TargetRule::PLAYER),
        &[Instruction::mill(PlayerSet::Targeted, 1)],
    )],
    ..CardRules::EMPTY
};
