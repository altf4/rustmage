pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::mill(PlayerSet::Controller, 1),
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
                        excluded: CREATURE_KIND | LAND_KIND,
                    },
                    tapped: false,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_UPKEEP,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::mill(PlayerSet::Controller, 1),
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
                        excluded: CREATURE_KIND | LAND_KIND,
                    },
                    tapped: false,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
