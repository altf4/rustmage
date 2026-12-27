const MODIFIER: StaticModifier = StaticModifier {
    own_turn: false,
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 1,
        other: false,
        keyword: Keywords::NONE,
        subtype: None,
        attacking: false,
        tokens: None,
        artifact: false,
    },
    stats: Stats {
        power: -1,
        toughness: 0,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::FIRST_STRIKE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::StaticModifier(0, MODIFIER)],
    }],
    extras: &CardExtras {
        static_modifiers: &[MODIFIER],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
