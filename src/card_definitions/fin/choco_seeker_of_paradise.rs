pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::attack_with(1, AttackerFilter::Subtype("Bird")),
            &[Instruction::LookTopOneToHandThenLandsTapped(
                AmountValue::DeclaredAttackerCount,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::LANDFALL,
            &[Instruction::grow(Subject::Source, 1, 0)],
        ),
    ],
    ..CardRules::EMPTY
};
