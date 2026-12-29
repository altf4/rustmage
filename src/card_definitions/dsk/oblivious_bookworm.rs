// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(3),
            Instruction::draw(1),
            Instruction::SkipIfFaceDownEntryOrTurnUp(1),
            Instruction::discard(1),
        ],
    }],
    ..CardRules::EMPTY
};
