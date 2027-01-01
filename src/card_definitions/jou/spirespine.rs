pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::BlocksEachCombat],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Modify,
            fragments: &[
                StaticAbilityFragment::AttachmentStats(Stats {
                    power: 4,
                    toughness: 1,
                }),
                StaticAbilityFragment::AttachedCreatureBlocksEachCombat,
            ],
        },
    ],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19556),
            ManaCost::with_symbols(4, &[ChoiceColor::Green]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
