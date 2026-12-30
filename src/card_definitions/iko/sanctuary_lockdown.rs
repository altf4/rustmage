pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::YOURS.with_subtype("Human")],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(2),
                filter: SacrificeFilter {
                    subtype: Some("Human"),
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::mana(generic(2))
        },
        one(TargetRule::OPPOSING_CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
