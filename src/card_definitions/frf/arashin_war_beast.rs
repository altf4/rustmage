pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceDealtCombatDamageToOneOrMoreBlockers,
        &[Instruction::ManifestLibraryTop],
    )],
    ..CardRules::EMPTY
};
