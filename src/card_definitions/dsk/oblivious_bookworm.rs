// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[
            Instruction::may(3),
            Instruction::draw(1),
            Instruction::SkipIfFaceDownEntryOrTurnUp(1),
            Instruction::discard(1),
        ],
    )],
    ..CardRules::EMPTY
};
