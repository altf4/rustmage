pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceCombatDamagePlayerOrBattle,
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
