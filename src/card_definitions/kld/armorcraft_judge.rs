pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::Draw(
        PlayerSet::Controller,
        AmountValue::Stat(StatValue::ControlledCreaturesWithCounter(
            CounterKind::PlusOne,
        )),
    )])],
    ..CardRules::EMPTY
};
