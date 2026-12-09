const SAPROLING: Instruction = Instruction::CreateTokens {
    token: Card::from_catalogue_id(6077),
    amount: 1,
    tapped: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfTransforms,
            targets: TargetPlan::NONE,
            program: &[SAPROLING],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[SAPROLING],
        },
    ],
    ..CardRules::EMPTY
};
