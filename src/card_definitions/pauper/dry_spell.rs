pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamageControlled {
            players: Some(PlayerSet::Each),
            controllers: PlayerSet::Each,
            kinds: 1,
            amount: AmountValue::Fixed(1),
        }],
    ),
    ..CardRules::EMPTY
};
