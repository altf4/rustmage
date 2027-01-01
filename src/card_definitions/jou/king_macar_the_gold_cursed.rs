pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesUntapped,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::may(2),
            Instruction::EXILE,
            Instruction::create_tokens(Card::from_catalogue_id(10352), 1),
        ],
    }],
    ..CardRules::EMPTY
};
