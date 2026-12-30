// Complete Oracle behavior, checked against pinned XMage or official release notes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::FaceDilemma(CastRelation::You),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
