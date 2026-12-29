pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            1,
            0,
        )],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 2,
        colored: [0, 0, 0, 1, 0, 0],
    })],
    ..CardRules::EMPTY
};
