// Oracle and official TRK release notes: one trigger for each dilemma faced.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::FaceDilemma(CastRelation::You),
        &[Instruction::lose_and_gain_life(2)],
    )],
    ..CardRules::EMPTY
};
