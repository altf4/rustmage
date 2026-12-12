pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::Connive {
                subject: Subject::Source,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Discarded {
                relation: CastRelation::You,
                one_or_more: true,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileEventGraveyardCardLinked],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnLinkedExileToHand],
        },
    ],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                generic: 0,
                colored: [1, 2, 0, 0, 0, 0],
            },
            ManaCost {
                generic: 0,
                colored: [1, 1, 1, 0, 0, 0],
            },
            ManaCost {
                generic: 0,
                colored: [0, 3, 0, 0, 0, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
