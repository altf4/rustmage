pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Smash the Chest",
                targets: one(TargetRule::ARTIFACT),
                program: &[Instruction::DESTROY],
            },
            SpellMode {
                text: "Pry It Open",
                targets: TargetPlan::NONE,
                program: &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
            },
        ])],
    }],

    ..CardRules::EMPTY
};
