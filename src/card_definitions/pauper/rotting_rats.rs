pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Discard(PlayerSet::Each, AmountValue::Fixed(1))],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 1,
        colored: [0, 0, 1, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};
