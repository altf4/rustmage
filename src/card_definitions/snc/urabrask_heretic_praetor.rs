// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_UPKEEP,
            targets: TargetPlan::NONE,
            program: &[Instruction::exile_and_play_this_turn(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::OPPONENT_UPKEEP,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReplaceNextDrawWithTopExilePlay(
                PlayerSet::Opponent,
            )],
        },
    ],
    ..CardRules::EMPTY
};
