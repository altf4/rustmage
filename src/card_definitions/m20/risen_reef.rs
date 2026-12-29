pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::SourceOr(&EntryPredicate::subtypes(&[
            "Elemental",
        ]))),
        &[Instruction::LookTopMayPutLandOntoBattlefieldTappedElseHand],
    )],
    ..CardRules::EMPTY
};
