pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokensScaled {
                token: Card(9597),
                amount: AmountValue::Stat(StatValue::PartySize),
                tapped: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::You,
                guard: StepGuard::Expression {
                    value: StatValue::PartySize,
                    minimum: Some(4),
                    maximum: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GrowPlayerCreatures {
                    players: PlayerSet::Controller,
                    power: 1,
                    toughness: 0,
                },
                Instruction::GrantControlledCreaturesThisTurn(Keywords::INDESTRUCTIBLE),
            ],
        },
    ],
    ..CardRules::EMPTY
};
