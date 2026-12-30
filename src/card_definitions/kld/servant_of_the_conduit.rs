pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(2),
        },
    ])],
    activated: &[ActivatedAbility::tap(&[
        Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
            kind: PlayerCounterKind::Energy,
            amount: 1,
        }),
        Instruction::AddMana(ManaProduction::any_color(1)),
    ])],
    ..CardRules::EMPTY
};
