const BATTLES: StatValue = StatValue::Sum(&[
    StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
    StatValue::Count(CountFilter {
        subtype: Some("Aura"),
        ..CountFilter::controlled(ENCHANTMENT_KIND)
    }),
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(BATTLES, 1, 1)),
            StaticAbilityFragment::ScalingModifier(ScalingModifier::attached_creature(
                BATTLES, 1, 1,
            )),
        ],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19599),
            ManaCost::with_symbols(2, &[ChoiceColor::White; 2]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
