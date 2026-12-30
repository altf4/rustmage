pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::YOUR_ARTIFACT_ENTERS),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                2,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::YOUR_ENCHANTMENT_ENTERS),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
