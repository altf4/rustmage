pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::RevealTargetHandExileExceptKindsUntilSourceLeaves {
                excluded: CREATURE_KIND | LAND_KIND,
            },
        ],
    }],
    ..CardRules::EMPTY
};
