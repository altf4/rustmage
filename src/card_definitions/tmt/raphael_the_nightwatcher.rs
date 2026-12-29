// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                attacking: true,
                ..CreatureFilter::YOURS
            },
            Keywords::DOUBLE_STRIKE,
        ))],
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
