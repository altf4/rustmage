pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CounterPlacedByYou {
            kind: CounterKind::PlusOne,
            filter: CountFilter::controlled(CREATURE_KIND),
        },
        &[
            Instruction::MayOncePerTurn { skip: 2 },
            Instruction::RecordOncePerTurn,
            Instruction::Draw(PlayerSet::Controller, AmountValue::CounterPlacementAmount),
        ],
    )],
    ..CardRules::EMPTY
};
