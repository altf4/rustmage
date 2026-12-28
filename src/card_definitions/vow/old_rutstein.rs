pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(1)),
                Instruction::CreateTokens {
                    players: PlayerSet::Controller,
                    token: Card::from_catalogue_id(5302),
                    amount: AmountValue::MilledCardKinds {
                        any: 2,
                        excluded: 0,
                    },
                    tapped: false,
                },
                Instruction::CreateTokens {
                    players: PlayerSet::Controller,
                    token: Card::from_catalogue_id(5249),
                    amount: AmountValue::MilledCardKinds {
                        any: 1,
                        excluded: 0,
                    },
                    tapped: false,
                },
                Instruction::CreateTokens {
                    players: PlayerSet::Controller,
                    token: Card::from_catalogue_id(5346),
                    amount: AmountValue::MilledCardKinds {
                        any: 0,
                        excluded: 3,
                    },
                    tapped: false,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(1)),
                Instruction::CreateTokens {
                    players: PlayerSet::Controller,
                    token: Card::from_catalogue_id(5302),
                    amount: AmountValue::MilledCardKinds {
                        any: 2,
                        excluded: 0,
                    },
                    tapped: false,
                },
                Instruction::CreateTokens {
                    players: PlayerSet::Controller,
                    token: Card::from_catalogue_id(5249),
                    amount: AmountValue::MilledCardKinds {
                        any: 1,
                        excluded: 0,
                    },
                    tapped: false,
                },
                Instruction::CreateTokens {
                    players: PlayerSet::Controller,
                    token: Card::from_catalogue_id(5346),
                    amount: AmountValue::MilledCardKinds {
                        any: 0,
                        excluded: 3,
                    },
                    tapped: false,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
