pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::controlled(CREATURE_KIND, false, Keywords::HASTE),
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
            ..ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
        },
        &[Instruction::create_tokens(
            Card::from_catalogue_id(19858),
            1,
        )],
    )],
    ..CardRules::EMPTY
};
