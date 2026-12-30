// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::SourceCounterSubtype {
            kind: CounterKind::PlusOne,
            minimum: 3,
            subtype: "Knight",
            keywords: Keywords::FLYING,
        }],
    }],
    ..CardRules::EMPTY
};
