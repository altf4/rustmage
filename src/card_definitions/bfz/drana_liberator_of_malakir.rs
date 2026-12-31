pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING.union(Keywords::FIRST_STRIKE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::put_group_counters(
            BattlefieldGroup::YOUR_ATTACKERS,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
