pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamagePlayersAndPermanents {
            players: PlayerSet::Opponent,
            permanent_controllers: PlayerSet::Opponent,
            kinds: 65,
            amount: AmountValue::Fixed(1),
        }],
    ),
    ..CardRules::EMPTY
};
