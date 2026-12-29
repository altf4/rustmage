pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            &[Instruction::CollectEvidence {
                threshold: 4,
                skip: 0,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::EvidenceCollected,
            &[Instruction::create_tokens(Card(5296), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
