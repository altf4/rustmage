const BRIMSTONE: &[Instruction] = &[
    Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 4, 0, 0])),
    Instruction::If {
        guard: StepGuard::Expression {
            value: StatValue::SourceCounters(CounterKind::Lore),
            minimum: Some(3),
            maximum: None,
        },
        skip: 1,
    },
    Instruction::ExileBattlefieldSourceReturn {
        transformed: false,
        under_owner: false,
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(9, 9),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE),
            program: &[Instruction::FightSource],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: BRIMSTONE,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: BRIMSTONE,
        },
    ],
    ..CardRules::EMPTY
};
