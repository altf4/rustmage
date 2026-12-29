pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &[Instruction::Endure {
            recipient: EndureRecipient::Source,
            amount: AmountValue::Fixed(2),
            token: Card(5326),
        }],
    )],
    ..CardRules::EMPTY
};
