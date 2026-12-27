const MODIFIER: StaticModifier = StaticModifier {
    own_turn: false,
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 0,
        other: true,
        keyword: Keywords::FLYING,
        subtype: None,
        attacking: false,
        tokens: None,
        artifact: false,
    },
    stats: Stats {
        power: 0,
        toughness: 1,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FLYING,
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
