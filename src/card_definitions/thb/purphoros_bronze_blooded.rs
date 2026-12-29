pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
                colors: colors::RED,
                minimum: 5,
            }],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::OTHER_YOURS,
                Keywords::HASTE,
            ))],
        },
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
        &[Instruction::PutHandPermanentSacrifice(SearchFilter::AllOf(
            &[
                SearchFilter::Creature,
                SearchFilter::AnyOf(&[SearchFilter::Colors(colors::RED), SearchFilter::Artifact]),
            ],
        ))],
    )],
    ..CardRules::EMPTY
};
