pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OpposingSourceDamagesYouOrControlledPermanent,
        &[
            Instruction::may(1),
            Instruction::DamagePlayers(PlayerSet::EventObjectController, AmountValue::Fixed(1)),
        ],
    )],
    ..CardRules::EMPTY
};
