pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            nontoken: true,
            ..DepartureRule::YOUR_OTHER_CREATURE_DIES
        }),
        &[Instruction::Endure {
            recipient: EndureRecipient::Source,
            amount: AmountValue::Fixed(2),
            token: Card(5326),
        }],
    )],
    keywords: Keywords::FLASH.union(Keywords::FIRST_STRIKE),
    ..CardRules::EMPTY
};
