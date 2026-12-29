pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::up_to(1, TargetRule::OPPOSING_CREATURE),
            ]),
            program: &[Instruction::Fight {
                source: 0,
                recipient: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::up_to(1, TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 1, 0, 0])),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::GreatestCreaturePower(CreatureFilter::YOURS),
            )],
        },
    ],
    ..CardRules::EMPTY
};
