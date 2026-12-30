// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5246), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::Expend(4),
            &[Instruction::grow(Subject::Source, 1, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
