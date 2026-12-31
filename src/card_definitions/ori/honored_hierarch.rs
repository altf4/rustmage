pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::RENOWN,
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::BecomeRenowned,
        ],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::VIGILANCE).when(StatValue::SourceRenowned),
            ),
            StaticAbilityFragment::TapMana {
                recipients: ManaRecipients::Source,
                condition: Some(StatValue::SourceRenowned),
                production: ManaProduction::any_color(1),
            },
        ],
    }],
    ..CardRules::EMPTY
};
