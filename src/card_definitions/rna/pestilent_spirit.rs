// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::MENACE.union(Keywords::DEATHTOUCH),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledInstantSorceryKeywords(
            Keywords::DEATHTOUCH,
        )],
    }],
    ..CardRules::EMPTY
};
