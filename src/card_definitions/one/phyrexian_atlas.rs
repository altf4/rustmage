pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesTapped,
        &[Instruction::LoseLife(
            PlayerSet::OpponentPoisonAtLeast(3),
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
