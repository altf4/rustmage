pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    3,
                    &[ChoiceColor::Green],
                ))],
                1,
            ),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
        ],
    )],
    ..CardRules::EMPTY
};
