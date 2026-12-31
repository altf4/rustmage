pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),

    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::HASTE).when(StatValue::SourceDashed),
        )],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::lose_life(2)],
    )],
    extras: &CardExtras {
        dash_cost: Some(ManaCost::with_symbols(
            2,
            &[ChoiceColor::Black, ChoiceColor::Black],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
