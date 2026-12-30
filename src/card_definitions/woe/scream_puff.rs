pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::create_tokens(Card(5246), 1)],
    )],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
