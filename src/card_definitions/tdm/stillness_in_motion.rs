// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::mill(PlayerSet::Controller, 3),
            Instruction::RefillEmptyLibraryFromGraveyard(5),
        ],
    )],
    ..CardRules::EMPTY
};
