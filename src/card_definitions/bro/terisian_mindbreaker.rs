pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::Mill(
            PlayerSet::Opponent,
            MillAmount::HalfLibraryRoundedUp,
        )],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 1,
        colored: [0, 3, 0, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};
