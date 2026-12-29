pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_ARTIFACT_ENTERS,
        targets: TargetPlan::NONE,
        program: &[Instruction::LookTopLandThenMayGraveyard],
    }],
    ..CardRules::EMPTY
};
