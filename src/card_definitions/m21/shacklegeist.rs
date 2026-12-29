pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CanBlockOnlyFlying],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(2),
                filter: SacrificeFilter {
                    subtype: Some("Spirit"),
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::ZERO
        },
        one(TargetRule::OPPOSING_CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
