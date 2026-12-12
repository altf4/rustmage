pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec {
            min: 0,
            max: 3,
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: true,
                nonland: true,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
        }),
        program: &[
            Instruction::DestroyTargetsRememberControllers,
            Instruction::CreateTokensForRememberedControllers(Card::from_catalogue_id(5313)),
        ],
    }],
    ..CardRules::EMPTY
};
