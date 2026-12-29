pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CollectEvidence {
            threshold: 4,
            skip: 0,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::EvidenceCollected,
            &[Instruction::create_tokens(Card(5266), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
