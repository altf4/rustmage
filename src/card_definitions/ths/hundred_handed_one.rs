pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White; 3])),
        &[Instruction::Monstrosity(AmountValue::Fixed(3))],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::REACH).when(StatValue::SourceMonstrous),
            ),
            StaticAbilityFragment::BlockAdditionalAttackersWhen {
                amount: 99,
                condition: StatValue::SourceMonstrous,
            },
        ],
    }],
    ..CardRules::EMPTY
};
