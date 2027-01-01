pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage_amount(AmountValue::Stat(StatValue::Count(
                CountFilter::in_your_graveyard(INSTANT_OR_SORCERY),
            ))),
            Instruction::scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
