// Transformed face of Aang, Swift Savior.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::put_group_counters(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                tapped: Some(true),
                ..BattlefieldFilter::YOUR_CREATURE
            }]),
            CounterKind::PlusOne,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
