const SAPROLING: Instruction = Instruction::create_tokens(Card::from_catalogue_id(6077), 1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::SelfTransforms, &[SAPROLING]),
        TriggeredAbility::dies(&[SAPROLING]),
    ],
    ..CardRules::EMPTY
};
