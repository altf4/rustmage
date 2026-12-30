pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &ActivatedAbility::reconfigure(generic(2)),
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::grow(Subject::Source, 2, 0)]),
        TriggeredAbility::untargeted(
            TriggerCondition::EquippedAttacks,
            &[Instruction::grow(Subject::Attached, 2, 0)],
        ),
    ],
    ..CardRules::EMPTY
};
