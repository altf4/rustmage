pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::damage_amount(AmountValue::Stat(StatValue::Count(
                CountFilter::in_your_graveyard(INSTANT_OR_SORCERY),
            ))),
            Instruction::ExileIfDiesThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
