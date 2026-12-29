pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(1)],
        },
    ],

    ..CardRules::EMPTY
};
