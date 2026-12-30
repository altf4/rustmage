pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_PERMANENT_DIES),
        &[Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(1),
        }],
    )],
    activated: &[ActivatedAbility::tap(&[
        Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
            kind: PlayerCounterKind::Energy,
            amount: 6,
        }),
        Instruction::CastLibraryTopFree(6),
        Instruction::BottomLookedLibraryRandom,
    ])],
    ..CardRules::EMPTY
};
