pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::create_tokens(Card(5296), 1)],
        )
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticRuleGrant(
            KeywordGrant::source(Keywords::CANT_BE_BLOCKED).when(StatValue::AtLeast {
                value: &StatValue::CardsDrawnThisTurn,
                minimum: 2,
            }),
        )],
    }],
    ..CardRules::EMPTY
};
