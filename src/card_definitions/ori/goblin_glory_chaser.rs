// Direct typed behavior from the pinned Oracle and XMage sources.
const RENOWN: TriggeredAbility = TriggeredAbility::untargeted(
    TriggerCondition::RENOWN,
    &[
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        Instruction::BecomeRenowned,
    ],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[RENOWN],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::MENACE).when(StatValue::SourceRenowned),
        )],
    }],
    ..CardRules::EMPTY
};
