pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::RENOWN,
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::BecomeRenowned,
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
        &[Instruction::Regenerate(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
