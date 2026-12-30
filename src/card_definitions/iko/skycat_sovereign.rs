const FLIERS: ScalingModifier = ScalingModifier::source(
    StatValue::OtherControlledCreatureKeywordCount(Keywords::FLYING),
    1,
    1,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(FLIERS)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            2,
            &[ChoiceColor::White, ChoiceColor::Blue],
        )),
        &[Instruction::create_tokens(
            Card::from_catalogue_id(10084),
            1,
        )],
    )],
    ..CardRules::EMPTY
};
