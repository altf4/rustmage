pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[
            Instruction::RevealTargetHandExileExceptKindsUntilSourceLeaves { excluded: 1 | 2 },
        ],
    }],
    ..CardRules::EMPTY
};
