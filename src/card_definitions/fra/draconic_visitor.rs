pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::ReplaceArtifactTokens(Card(5288)),
        )],
    }],
    extras: &CardExtras {
        replacement_effects: &[ReplacementSpec::ReplaceArtifactTokens(Card(5288))],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
