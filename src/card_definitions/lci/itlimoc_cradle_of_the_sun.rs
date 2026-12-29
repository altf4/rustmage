pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::ChoiceStat {
            colors: colors::GREEN,
            amount: &StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
        })]),
    ],
    ..CardRules::EMPTY
};
