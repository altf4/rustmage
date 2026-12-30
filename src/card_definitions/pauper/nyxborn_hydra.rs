const KEYWORDS: Keywords = Keywords::REACH.union(Keywords::TRAMPLE);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    keywords: KEYWORDS,
    static_groups: &[StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(KEYWORDS),
            StaticAbilityFragment::ScalingModifier(ScalingModifier::attached_creature(
                StatValue::SourceCounters(CounterKind::PlusOne),
                1,
                1,
            )),
        ],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(18178),
            ManaCost::with_symbols(0, &[ChoiceColor::Green, ChoiceColor::Green]),
        )),
        x_symbols: 1,
        x_entry_counters: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
