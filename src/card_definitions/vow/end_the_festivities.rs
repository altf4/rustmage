pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamageControlled {
            players: Some(PlayerSet::Opponent),
            controllers: PlayerSet::Opponent,
            kinds: 65,
            amount: AmountValue::Fixed(1),
        }],
    ),
    ..CardRules::EMPTY
};
