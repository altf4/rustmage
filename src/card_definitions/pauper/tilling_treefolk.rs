pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(2, TargetRule::in_your_graveyard(2)),
        program: &[Instruction::May { skip: 1 }, Instruction::ReturnToHand],
    }],
    ..CardRules::EMPTY
};
