// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Expend(4),
        &[Instruction::damage_players(PlayerSet::Opponent, 2)],
    )],
    ..CardRules::EMPTY
};
