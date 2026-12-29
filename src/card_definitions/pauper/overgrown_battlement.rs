pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::ChoiceStat {
            colors: colors::GREEN,
            amount: &StatValue::ControlledCreatureKeywordCount(Keywords::DEFENDER),
        },
    )])],
    ..CardRules::EMPTY
};
