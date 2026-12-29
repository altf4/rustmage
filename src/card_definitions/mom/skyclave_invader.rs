pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTransforms,
        &[Instruction::LookTopMayPutLandOntoBattlefieldElseHand],
    )],
    ..CardRules::EMPTY
};
