pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileUntilTotalManaValue {
            players: PlayerSet::Opponent,
            minimum: 20,
        }],
    ),
    ..CardRules::EMPTY
};
