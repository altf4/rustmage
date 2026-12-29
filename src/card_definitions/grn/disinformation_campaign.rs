pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::draw(1),
            Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::Surveilled,
            &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
        ),
    ],
    ..CardRules::EMPTY
};
