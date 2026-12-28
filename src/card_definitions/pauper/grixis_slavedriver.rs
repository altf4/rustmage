pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLeaves,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card(5258),
            amount: 1,
            tapped: false,
        }],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 3,
        colored: [0, 0, 1, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};
