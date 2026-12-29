pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::LIFELINK,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::LifeGained {
                first_only: false,
                own_turn: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::AffectBattlefieldGroup {
                filters: &[BattlefieldFilter::YOUR_CREATURE],
                predicates: &[TargetPredicate::Legendary],
                effect: BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::SourceCounterQuantity(CounterKind::PlusOne),
                },
            }],
        },
    ],
    ..CardRules::EMPTY
};
