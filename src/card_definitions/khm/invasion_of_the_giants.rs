const GIANT_DISCOUNT: Instruction = Instruction::ReduceNextSubtypeSpellCostThisTurn {
    subtype: "Giant",
    amount: 2,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::scry(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::draw(1),
                Instruction::MayRevealHandSubtype {
                    subtype: "Giant",
                    skip: 1,
                },
                Instruction::Reflexive { ability: 3 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[GIANT_DISCOUNT],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: true,
                },
                object(64),
            ])),
            program: &[Instruction::damage(2)],
        },
    ],
    ..CardRules::EMPTY
};
