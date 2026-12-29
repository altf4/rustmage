pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::Untap(Subject::Source)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::LAND),
        &[Instruction::Untap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
