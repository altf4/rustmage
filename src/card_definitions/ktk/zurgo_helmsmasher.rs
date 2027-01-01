pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 2),
    keywords: Keywords::HASTE,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttacksEachCombat],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::INDESTRUCTIBLE).during_your_turn(),
            )],
        },
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DamagedCreatureDies,
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
