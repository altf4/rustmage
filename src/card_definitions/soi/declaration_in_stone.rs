pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::ExileSameNamedCreaturesRememberNontokens,
            Instruction::Investigate {
                players: PlayerSet::RememberedControllers,
                clue: Card::from_catalogue_id(5296),
                amount: AmountValue::MovedCount,
            },
        ],
    ),
    ..CardRules::EMPTY
};
