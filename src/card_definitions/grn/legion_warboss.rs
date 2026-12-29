pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::Attacking,
                },
                predicate: &TargetPredicate::PowerLessThanSourcePower,
            }),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokensWithKeywordsAttackThisCombat {
                token: Card(5324),
                amount: 1,
                keywords: Keywords::HASTE,
            }],
        },
    ],
    ..CardRules::EMPTY
};
