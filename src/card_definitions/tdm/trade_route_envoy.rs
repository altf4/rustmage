// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::IfAmountAtLeast {
            value: AmountValue::Stat(StatValue::CounterBearingCreatures),
            minimum: 1,
            skip: 1,
        },
        Instruction::DrawRemembered(AmountValue::Fixed(1)),
        Instruction::IfNoRememberedDraws { skip: 1 },
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
    ])],
    ..CardRules::EMPTY
};
