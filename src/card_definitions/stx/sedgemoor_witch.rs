pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::CounterRelatedUnlessPayLife(3)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
            &[Instruction::create_tokens(Card::from_catalogue_id(8985), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
