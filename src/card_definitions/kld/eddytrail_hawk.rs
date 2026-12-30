pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(2),
        }]),
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::OTHER_CREATURE,
                predicate: &TargetPredicate::Attacking,
            }),
            program: &[
                Instruction::MayPayPlayerCounters {
                    cost: PlayerCounterCost {
                        kind: PlayerCounterKind::Energy,
                        amount: 1,
                    },
                    skip: 1,
                },
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::FLYING,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
