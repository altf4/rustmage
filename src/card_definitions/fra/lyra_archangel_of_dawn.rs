pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        &[Instruction::put_group_counters(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                subtype: Some("Angel"),
                ..BattlefieldFilter::YOURS
            }]),
            CounterKind::PlusOne,
            1,
        )],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
