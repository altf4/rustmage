pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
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
    keywords: Keywords::NONE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::FIRST_STRIKE).during_your_turn(),
        )],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Ratcatcher Trainee // Pest Problem"),
        adventure_spell: Some(Card(5217)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
