pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CombatRestriction(
            CombatRestriction {
                subject: Subject::Source,
                attack: true,
                block: false,
                unless: Some(StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Mountain"),
                        ..CountFilter::battlefield(CastRelation::Any, LAND_KIND)
                    }),
                    1,
                )),
            },
        )],
    }],
    ..CardRules::EMPTY
};
