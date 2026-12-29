pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::draw(1), Instruction::discard(1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::DiscardedSubtypeOrDisturb("Spirit"),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
