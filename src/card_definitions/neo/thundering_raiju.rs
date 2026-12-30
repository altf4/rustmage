pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::DamagePlayers(
                PlayerSet::Opponent,
                AmountValue::Stat(StatValue::OtherControlledModifiedCreatures),
            ),
        ],
    }],
    ..CardRules::EMPTY
};
