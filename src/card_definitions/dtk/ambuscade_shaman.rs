pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::kinds(CREATURE_KIND)),
        &[Instruction::grow(Subject::Entering, 2, 2)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::HASTE).when(StatValue::SourceDashed),
        )],
    }],
    extras: &CardExtras {
        dash_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
