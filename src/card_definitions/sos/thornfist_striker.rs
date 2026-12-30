pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::ward::<1>()],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::CreatureGroupScaling {
                filters: &[CreatureFilter::YOURS],
                value: StatValue::ControllerGainedLife,
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::matching(CreatureFilter::YOURS, Keywords::TRAMPLE)
                    .when(StatValue::ControllerGainedLife),
            ),
        ],
    }],
    ..CardRules::EMPTY
};
