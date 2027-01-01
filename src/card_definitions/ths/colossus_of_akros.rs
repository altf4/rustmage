pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(10, 10),
    keywords: Keywords::DEFENDER.union(Keywords::INDESTRUCTIBLE),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(10)),
        &[Instruction::Monstrosity(AmountValue::Fixed(10))],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::TRAMPLE).when(StatValue::SourceMonstrous),
            ),
            StaticAbilityFragment::AttackWithoutDefenderWhen(StepGuard::at_least(
                StatValue::SourceMonstrous,
                1,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
