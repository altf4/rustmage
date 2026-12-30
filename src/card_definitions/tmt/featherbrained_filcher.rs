// Direct typed behavior from the pinned Oracle and complete XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfLeaves,
        &[Instruction::create_tokens(Card(5246), 1)],
    )],
    ..CardRules::EMPTY
};
