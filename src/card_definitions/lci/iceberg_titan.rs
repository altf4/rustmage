pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::ARTIFACT_OR_CREATURE),
        program: &[Instruction::may(1), Instruction::TapOrUntap],
    }],
    ..CardRules::EMPTY
};
