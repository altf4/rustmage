pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamagePlayerCreatures {
            players: PlayerSet::Each,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
