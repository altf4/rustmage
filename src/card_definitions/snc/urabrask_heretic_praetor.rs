// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::exile_and_play_this_turn(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::OPPONENT_UPKEEP,
            &[Instruction::ReplaceNextDrawWithTopExilePlay(
                PlayerSet::Opponent,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
