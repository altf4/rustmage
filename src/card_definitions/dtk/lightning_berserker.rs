pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),

    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::HASTE).when(StatValue::SourceDashed),
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::RED),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    extras: &CardExtras {
        dash_cost: Some(ManaCost::RED),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
