pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::PutCounters {
        subject: Subject::Source,
        kind: CounterKind::PlusOne,
        amount: AmountValue::Stat(StatValue::Devotion(ChoiceColor::Green)),
    }])],
    ..CardRules::EMPTY
};
