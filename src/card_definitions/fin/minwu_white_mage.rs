// Each controlled Cleric permanent receives the counter.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        &[Instruction::put_group_counters(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                subtype: Some("Cleric"),
                ..BattlefieldFilter::YOURS
            }]),
            CounterKind::PlusOne,
            1,
        )],
    )],
    keywords: Keywords::VIGILANCE.union(Keywords::LIFELINK),
    ..CardRules::EMPTY
};
