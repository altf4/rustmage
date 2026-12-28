// Direct typed behavior from the paired Oracle and pinned XMage sources.

const CREATE_KNIGHTS: &[Instruction] = &[Instruction::CreateTokens {
    token: Card(5236),
    amount: 3,
    tapped: false,
}];

const fn knights(number: u16) -> TriggeredAbility {
    TriggeredAbility {
        condition: TriggerCondition::Chapter { number },
        targets: TargetPlan::NONE,
        program: CREATE_KNIGHTS,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::INDESTRUCTIBLE,
    triggers: &[
        knights(1),
        knights(2),
        knights(3),
        knights(4),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 5 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::grow_creatures(CreatureSet::OTHER_YOURS, 2, 2),
                Instruction::PutCreatureCounters {
                    creatures: CreatureSet::OTHER_YOURS,
                    kind: CounterKind::Indestructible,
                    amount: 1,
                    remember: false,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
