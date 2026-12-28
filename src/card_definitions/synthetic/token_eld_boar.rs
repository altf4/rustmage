const FOOD: Card = Card::from_catalogue_id(5246);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    deck_limit: None,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(FOOD, 1)],
    }],
    ..CardRules::EMPTY
};
