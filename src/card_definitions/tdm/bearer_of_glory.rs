pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::White])),
        &[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            1,
            1,
        )],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::FIRST_STRIKE).during_your_turn(),
        )],
    }],
    ..CardRules::EMPTY
};
