pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::ChooseOpposingCreatureForDeparture {
            other_power: -2,
            other_toughness: -2,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::ChosenCreatureLeaves,
            &[Instruction::TransformSource],
        ),
    ],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
