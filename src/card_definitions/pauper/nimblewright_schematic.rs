pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card(7505),
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
