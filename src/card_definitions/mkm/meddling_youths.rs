pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::attack_with(3, AttackerFilter::Any),
        &[Instruction::create_tokens(Card(5296), 1)],
    )],
    keywords: Keywords::HASTE,
    ..CardRules::EMPTY
};
