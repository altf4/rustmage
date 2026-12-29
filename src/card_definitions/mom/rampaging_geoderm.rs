pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackDeclared {
            minimum: 1,
            power_min: None,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Attacking,
        }),
        program: &[
            Instruction::IfTargetAttackingBattle { skip: 2 },
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, 1, 1),
        ],
    }],
    ..CardRules::EMPTY
};
