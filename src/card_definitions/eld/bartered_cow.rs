const FOOD: &[Instruction] = &[Instruction::create_tokens(Card::from_catalogue_id(5246), 1)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::dies(FOOD),
        TriggeredAbility::untargeted(TriggerCondition::SelfDiscarded, FOOD),
    ],
    ..CardRules::EMPTY
};
