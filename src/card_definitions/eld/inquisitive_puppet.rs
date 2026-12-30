const HUMAN: Card = Card::from_catalogue_id(5254);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(1)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::create_tokens(HUMAN, 1)],
    )],
    ..CardRules::EMPTY
};
