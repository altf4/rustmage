pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING
        .union(Keywords::VIGILANCE)
        .union(Keywords::HASTE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::PlayerAttacksWithAtLeast(3),
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::PlayerAttacksWithAtLeast(5),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::damage_players(PlayerSet::Opponent, 3),
                Instruction::gain_life(3),
            ],
        },
    ],
    ..CardRules::EMPTY
};
