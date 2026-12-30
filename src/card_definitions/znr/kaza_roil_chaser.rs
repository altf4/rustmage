const WIZARDS: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Wizard"),
    ..CountFilter::controlled(0)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    activated: &[ActivatedAbility::tap(&[
        Instruction::ReduceNextInstantSorceryCostThisTurn(AmountValue::Stat(WIZARDS)),
    ])],
    ..CardRules::EMPTY
};
