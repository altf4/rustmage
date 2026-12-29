pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDiesWithCounterAtLeast {
            kind: CounterKind::PlusOne,
            minimum: 1,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
