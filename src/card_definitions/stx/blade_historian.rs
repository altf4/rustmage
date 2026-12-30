const ATTACKERS: KeywordGrant = KeywordGrant::matching(
    CreatureFilter {
        attacking: true,
        ..CreatureFilter::YOURS
    },
    Keywords::DOUBLE_STRIKE,
);
const fn hybrid(red: u32) -> ManaCost {
    ManaCost {
        generic: 0,
        colored: [4 - red, 0, 0, red, 0, 0],
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(ATTACKERS)],
    }],
    extras: &CardExtras {
        cost_alternatives: &[hybrid(1), hybrid(2), hybrid(3), hybrid(4)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
