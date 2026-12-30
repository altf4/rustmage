pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::ChoiceStat {
            colors: colors::GREEN,
            amount: &StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
        },
    )])],

    ..CardRules::EMPTY
};
