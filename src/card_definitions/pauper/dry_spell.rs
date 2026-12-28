pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamagePlayersAndTheirCreatures {
            players: PlayerSet::Each,
            amount: AmountValue::Fixed(1),
        }],
    ),
    ..CardRules::EMPTY
};
