pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedAttacks,
        &[Instruction::put_counters(
            Subject::Attached,
            CounterKind::PlusOne,
            1,
        )],
    )],
    activated: &[ActivatedAbility::equip(generic(2))],

    ..CardRules::EMPTY
};
