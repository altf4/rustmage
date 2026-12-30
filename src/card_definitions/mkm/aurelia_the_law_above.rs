pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING
        .union(Keywords::VIGILANCE)
        .union(Keywords::HASTE),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::PlayerAttacksWithAtLeast(3),
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::PlayerAttacksWithAtLeast(5),
            &[
                Instruction::damage_players(PlayerSet::Opponent, 3),
                Instruction::gain_life(3),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
