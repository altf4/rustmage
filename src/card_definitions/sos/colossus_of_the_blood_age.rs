// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::damage_players(PlayerSet::Opponent, 3),
                Instruction::gain_life(3),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::DiscardThenDraw {
                players: PlayerSet::Controller,
                count: DiscardCount::Any,
                bonus: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
