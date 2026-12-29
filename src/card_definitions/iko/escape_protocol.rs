pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Cycled {
                first_each_turn: false,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayMana {
                    cost: generic(1),
                    skip: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
            program: &[Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};
