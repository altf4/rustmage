pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDamaged,
        &[Instruction::put_group_counters(
            BattlefieldGroup::YOUR_OTHER_CREATURES,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
