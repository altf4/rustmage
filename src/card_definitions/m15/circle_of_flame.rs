pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::NonflyingCreatureAttacksYouOrPlaneswalker,
        &[Instruction::DamageToEventObject {
            amount: AmountValue::Fixed(1),
            remember_subtype: None,
        }],
    )],
    ..CardRules::EMPTY
};
