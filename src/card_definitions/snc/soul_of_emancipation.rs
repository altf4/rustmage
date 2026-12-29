pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            3,
            TargetRule::Object(ObjectTarget {
                other: true,
                nonland: true,
                ..ObjectTarget::ANY
            }),
        ),
        program: &[
            Instruction::DestroyTargetsRememberControllers,
            Instruction::CreateTokensForRememberedControllers(Card::from_catalogue_id(5313)),
        ],
    }],
    ..CardRules::EMPTY
};
