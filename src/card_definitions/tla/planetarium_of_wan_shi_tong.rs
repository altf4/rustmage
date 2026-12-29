// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::scry(2)],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ScryOrSurveil,
        &[Instruction::LookLibraryTopMayCastFreeOncePerTurn],
    )],
    ..CardRules::EMPTY
};
