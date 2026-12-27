pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LandEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card(6979),
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
