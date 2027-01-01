pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::MustBeBlockedByAll,
                StaticAbilityFragment::AttachedAttackerMustBeBlockedByAll,
            ],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
        },
    ],
    extras: &CardExtras {
        bestow: Some((
            Card(19646),
            ManaCost::with_symbols(5, &[ChoiceColor::Green]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
