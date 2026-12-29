pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                tokens: Some(false),
                ..SacrificeFilter::OTHER_CREATURE
            })),
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue]))
        },
        &[Instruction::CreateTokenSizedFromSacrificedToughness { token: Card(7800) }],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter::YOURS.with_subtype("Zombie"),
            Keywords::FLYING,
        ))],
    }],
    ..CardRules::EMPTY
};
