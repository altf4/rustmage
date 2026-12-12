pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::creature_you_control()),
        program: &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::DamagePlayersScaled(
                PlayerSet::Opponent,
                AmountValue::Stat(StatValue::OtherControlledModifiedCreatures),
            ),
        ],
    }],
    ..CardRules::EMPTY
};
