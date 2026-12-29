pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5298),
            amount: AmountValue::LifeGainedThisTurn,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};
