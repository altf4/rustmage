// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeManaAndTapPermanents {
            mana: ManaCost {
                colored: [0, 1, 0, 0, 0, 0],
                generic: 3,
            },
            count: 1,
            filter: SacrificeFilter::ARTIFACT,
        }],
    }],
    ..CardRules::EMPTY
};
