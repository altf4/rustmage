// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_CREATURE_ENTERS,
        targets: TargetPlan::NONE,
        program: &[Instruction::May { skip: 1 }, Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
