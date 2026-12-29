pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileOpposingCreatureDeathPlain),
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::EACH_END_STEP,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(5483),
                amount: AmountValue::OpponentCreaturesExiledThisTurn,
                tapped: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};
