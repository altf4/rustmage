pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::ChoiceStat {
            colors: colors::GREEN,
            amount: &StatValue::Devotion(ChoiceColor::Green),
        },
    )])],
    ..CardRules::EMPTY
};
