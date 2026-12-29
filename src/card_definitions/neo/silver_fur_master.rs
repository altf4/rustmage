pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        0,
        &[ChoiceColor::Blue, ChoiceColor::Black],
    ))],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::NinjutsuActivationReduction(1)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupBonus {
                filters: &[
                    CreatureFilter::OTHER_YOURS.with_subtype("Ninja"),
                    CreatureFilter::OTHER_YOURS.with_subtype("Rogue"),
                ],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            }],
        },
    ],
    ..CardRules::EMPTY
};
