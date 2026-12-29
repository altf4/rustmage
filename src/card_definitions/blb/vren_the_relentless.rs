pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileOpposingCreatureDeathPlain),
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::untargeted(
            TriggerCondition::EACH_END_STEP,
            &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(5483),
                amount: AmountValue::OpponentCreaturesExiledThisTurn,
                tapped: false,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
