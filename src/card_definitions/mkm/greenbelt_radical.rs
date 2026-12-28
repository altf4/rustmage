pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCreatureCounters {
                creatures: CreatureSet::YOURS,
                kind: CounterKind::PlusOne,
                amount: 1,
                remember: false,
            },
            Instruction::grant_creatures(CreatureSet::YOURS, Keywords::TRAMPLE),
        ],
    }],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(ManaCost {
            colored: [0, 0, 0, 0, 2, 0],
            generic: 5,
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
