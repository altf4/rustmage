pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 8),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTransforms,
        &[Instruction::ReturnCreaturesWithoutSubtype("Horror")],
    )],
    ..CardRules::EMPTY
};
