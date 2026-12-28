// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant {
            condition: None,
            requires_life_gain: false,
            filter: CreatureFilter {
                attacking: true,
                ..CreatureFilter::YOURS
            },
            source_only: false,
            own_turn: false,
            keywords: Keywords::DOUBLE_STRIKE,
        })],
    }],
    extras: &CardExtras {
        sneak_costs: &[ManaCost {
            colored: [0, 0, 0, 2, 0, 0],
            generic: 1,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
