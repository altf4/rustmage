pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[Instruction::CreateTokens {
            players: PlayerSet::Targeted,
            token: Card::from_catalogue_id(5302),
            amount: AmountValue::Fixed(2),
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
