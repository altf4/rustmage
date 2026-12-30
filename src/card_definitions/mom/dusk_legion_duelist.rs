pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::SelfCountersAdded {
            kind: CounterKind::PlusOne,
            controller_only: false,
        }),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
