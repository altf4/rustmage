pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(5249),
            amount: AmountValue::PlusOneCountersPutOnControlledCreaturesThisTurn,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
