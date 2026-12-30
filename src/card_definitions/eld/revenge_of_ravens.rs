pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreatureAttacksYouOrPlaneswalker,
        &[
            Instruction::LoseLife(PlayerSet::EventObjectController, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    )],
    ..CardRules::EMPTY
};
