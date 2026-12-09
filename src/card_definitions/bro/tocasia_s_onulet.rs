pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLeaves,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 3,
        colored: [1, 0, 0, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};
