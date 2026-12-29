pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::SourceOr(
            &EntryPredicate::subtypes(&["Elemental"]),
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::LookTopMayPutLandOntoBattlefieldTappedElseHand],
    }],
    ..CardRules::EMPTY
};
