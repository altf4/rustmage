pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        program: &[Instruction::Mill(
            PlayerSet::Targeted,
            MillAmount::HalfLibraryRoundedUp,
        )],
    }],
    ..CardRules::EMPTY
};
