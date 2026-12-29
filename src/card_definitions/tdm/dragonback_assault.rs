pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::damage_group(
            BattlefieldGroup::CREATURES_OR_PLANESWALKERS,
            AmountValue::Fixed(3),
        )]),
        TriggeredAbility::untargeted(
            TriggerCondition::LANDFALL,
            &[Instruction::create_tokens(Card(5293), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
