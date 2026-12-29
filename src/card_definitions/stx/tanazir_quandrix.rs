pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::DoubleCounterKind {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::May { skip: 1 },
                Instruction::SetPermanentGroupBaseStats {
                    filters: &[BattlefieldFilter::YOUR_CREATURE],
                    exclude_source: true,
                    power: Some(ResolvedStatValue::SourcePower),
                    toughness: Some(ResolvedStatValue::SourceToughness),
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
