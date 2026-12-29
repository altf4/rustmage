// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Expend(4),
        &[
            Instruction::may(2),
            Instruction::DiscardHandRememberCount(PlayerSet::Controller),
            Instruction::draw(2),
        ],
    )],
    ..CardRules::EMPTY
};
