pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5302),
            amount: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};
