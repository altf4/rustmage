const SOLO: KeywordGrant = KeywordGrant {
    condition: Some(StatValue::Not(&StatValue::OtherAttackingCreatureCount)),
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 0,
        other: false,
        subtype: None,
        keyword: Keywords::NONE,
        attacking: true,
        tokens: None,
        artifact: false,
    },
    source_only: true,
    own_turn: false,
    keywords: Keywords::CANT_BE_BLOCKED,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        keyword_grants: &[SOLO],
        transforming_double_face: true,
        disturb_cost: Some(ManaCost {
            generic: 3,
            colored: [0, 1, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticRuleGrant(0, SOLO)],
    }],
    ..CardRules::EMPTY
};
