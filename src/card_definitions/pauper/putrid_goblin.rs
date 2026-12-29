pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ReturnDeath(ReturnDeathFilter::SourceWithoutCounter(
            CounterKind::MinusOne,
        )),
        &[Instruction::ReturnDeathCard(ReturnKind::Persist)],
    )],
    ..CardRules::EMPTY
};
