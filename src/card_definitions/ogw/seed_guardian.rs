pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::dies(&[Instruction::CreateSizedToken {
        token: Card::from_catalogue_id(5614),
        size: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
            CREATURE_KIND,
        ))),
    }])],
    ..CardRules::EMPTY
};
