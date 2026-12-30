// Oracle and pinned XMage evidence are recorded in the paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 7),
    keywords: Keywords::VIGILANCE
        .union(Keywords::TRAMPLE)
        .union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::CastManaValueAtLeastFourThisTurn,
            event: &TriggerCondition::SelfAttacks,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
