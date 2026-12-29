pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersIfCastFromOwnHand,
        &[Instruction::ReturnNonlandsWithoutSubtypes(&[
            "Giant", "Wizard",
        ])],
    )],
    ..CardRules::EMPTY
};
