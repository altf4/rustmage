const CREATURES: StatValue =
    StatValue::Count(CountFilter::graveyard(CastRelation::Any, CREATURE_KIND));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(CREATURES, 1, 1)),
            StaticAbilityFragment::ScalingModifier(ScalingModifier::attached_creature(
                CREATURES, 1, 1,
            )),
        ],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19790),
            ManaCost::with_symbols(2, &[ChoiceColor::Black; 2]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
