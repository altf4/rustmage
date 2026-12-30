pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::CardsLeaveGraveyard(0),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::dies(&[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::DeathEventPower,
        )]),
    ],
    ..CardRules::EMPTY
};
