pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::attacks(&[Instruction::Mobilize {
        token: Card(5255),
        amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
            CREATURE_KIND,
        ))),
    }])],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
