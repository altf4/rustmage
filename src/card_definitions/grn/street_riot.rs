const TRAMPLE: KeywordGrant =
    KeywordGrant::matching(CreatureFilter::YOURS, Keywords::TRAMPLE).during_your_turn();

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::CreatureGroupScaling {
                filters: &[CreatureFilter::YOURS],
                value: StatValue::ControllerTurn,
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
            StaticAbilityFragment::KeywordGrant(TRAMPLE),
        ],
    }],
    ..CardRules::EMPTY
};
