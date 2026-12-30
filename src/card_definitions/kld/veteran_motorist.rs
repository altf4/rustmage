pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::scry(2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfCrewsVehicle,
            &[Instruction::grow(Subject::Entering, 1, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
