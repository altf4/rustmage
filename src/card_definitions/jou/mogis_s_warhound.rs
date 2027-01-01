pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttacksEachCombat],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Modify,
            fragments: &[
                StaticAbilityFragment::attachment_stats(2, 2),
                StaticAbilityFragment::AttachedCreatureAttacksEachCombat,
            ],
        },
    ],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19524),
            ManaCost::with_symbols(2, &[ChoiceColor::Red]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
