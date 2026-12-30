// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility::untargeted(
            TriggerCondition::FirstTargetedByController,
            &[Instruction::exile_and_play_this_turn(1)],
        ),
    ],
    keywords: Keywords::HASTE,
    ..CardRules::EMPTY
};
