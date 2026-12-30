pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        &[
            Instruction::cannot_be_blocked(Subject::Source),
            Instruction::IfAmountAtLeast {
                value: AmountValue::CastOrCopySpellManaValue,
                minimum: 5,
                skip: 1,
            },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    )],
    ..CardRules::EMPTY
};
