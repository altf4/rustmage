// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::mill(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};
