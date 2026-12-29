const FIRST_STRIKE: KeywordGrant = KeywordGrant::source(Keywords::FIRST_STRIKE).during_your_turn();

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(FIRST_STRIKE)],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            generic: 1,
            colored: [1, 0, 0, 0, 0, 0],
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
