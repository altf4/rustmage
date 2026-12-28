pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::PlayerCounterProhibition {
                    kind: PlayerCounterKind::Poison,
                    relation: CastRelation::Any,
                },
                StaticAbilityFragment::PlayerCounterProhibition {
                    kind: PlayerCounterKind::Energy,
                    relation: CastRelation::Any,
                },
                StaticAbilityFragment::PlayerCounterProhibition {
                    kind: PlayerCounterKind::Experience,
                    relation: CastRelation::Any,
                },
                StaticAbilityFragment::PlayerCounterProhibition {
                    kind: PlayerCounterKind::Rad,
                    relation: CastRelation::Any,
                },
                StaticAbilityFragment::PlayerCounterProhibition {
                    kind: PlayerCounterKind::Ticket,
                    relation: CastRelation::Any,
                },
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CounterProhibition(1 | 2 | 16 | 32)],
        },
    ],
    ..CardRules::EMPTY
};
