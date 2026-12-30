pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::Mill(
            PlayerSet::Targeted,
            MillAmount::HalfLibraryRoundedUp,
        )],
    }],
    ..CardRules::EMPTY
};
