pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CantAttackAlone],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Modify,
            fragments: &[
                StaticAbilityFragment::attachment_stats(3, 2),
                StaticAbilityFragment::AttachedCreatureCantAttackAlone,
            ],
        },
    ],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19550),
            ManaCost::with_symbols(4, &[ChoiceColor::White]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
