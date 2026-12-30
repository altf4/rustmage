pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YouAttack,
        &[Instruction::create_tokens(Card(5316), 1)],
    )],
    keywords: Keywords::HASTE,
    ..CardRules::EMPTY
};
