pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::discard_up_to_draw(1)],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 1,
        colored: [0, 0, 0, 1, 0, 0],
    })],
    ..CardRules::EMPTY
};
