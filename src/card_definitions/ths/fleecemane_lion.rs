pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            3,
            &[ChoiceColor::Green, ChoiceColor::White],
        )),
        &[Instruction::Monstrosity(AmountValue::Fixed(1))],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE))
                .when(StatValue::SourceMonstrous),
        )],
    }],
    ..CardRules::EMPTY
};
