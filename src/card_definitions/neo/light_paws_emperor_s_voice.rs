pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSubtypeEntersIfCastByController("Aura"),
        &[
            Instruction::may(1),
            Instruction::SearchUniquelyNamedAuraForSourceAtMostEventManaValue,
        ],
    )],
    ..CardRules::EMPTY
};
