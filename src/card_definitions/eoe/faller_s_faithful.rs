pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE),
        program: &[
            Instruction::DESTROY,
            Instruction::DrawTargetControllerIfUndamaged(2),
        ],
    }],
    ..CardRules::EMPTY
};
