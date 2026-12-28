pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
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
    keywords: Keywords::FLYING.union(Keywords::FLASH),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CastTiming(CastFilter::Sorcery),
            StaticAbilityFragment::CastTiming(CastFilter::Subtype("Dragon")),
        ],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Whirlwing Stormbrood // Dynamic Soar"),
        omen_spell: Some(Card(5227)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
