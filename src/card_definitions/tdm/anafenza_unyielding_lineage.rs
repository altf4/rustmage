pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::YOUR_OTHER_CREATURE_DIES.nontoken(),
        &[Instruction::Endure {
            recipient: EndureRecipient::Source,
            amount: AmountValue::Fixed(2),
            token: Card(5326),
        }],
    )],
    keywords: Keywords::FLASH.union(Keywords::FIRST_STRIKE),
    ..CardRules::EMPTY
};
