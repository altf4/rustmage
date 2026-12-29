pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::grow(Subject::Attached, 2, 2)],
    )],
    activated: &[ActivatedAbility::equip(generic(1))],
    ..CardRules::EMPTY
};
