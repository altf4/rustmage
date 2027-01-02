pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Intimidate],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::attachment_stats(2, 2),
                StaticAbilityFragment::AttachedIntimidate,
            ],
        },
    ],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19732),
            ManaCost::with_symbols(5, &[ChoiceColor::Black]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
