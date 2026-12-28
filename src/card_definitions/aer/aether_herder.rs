// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Controller,
                kind: PlayerCounterKind::Energy,
                amount: AmountValue::Fixed(2),
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayPlayerCounters {
                    cost: PlayerCounterCost {
                        kind: PlayerCounterKind::Energy,
                        amount: 2,
                    },
                    skip: 1,
                },
                Instruction::CreateTokens {
                    token: Card::from_catalogue_id(5487),
                    amount: 1,
                    tapped: false,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
