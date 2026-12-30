pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::ChoiceStat {
            colors: colors::ALL,
            amount: &StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
        },
    )])],
    ..CardRules::EMPTY
};
