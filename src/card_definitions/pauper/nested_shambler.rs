pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5304),
            amount: AmountValue::SourceLastKnownPower,
            tapped: true,
        }],
    }],
    ..CardRules::EMPTY
};
