pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5238),
        1,
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(8)),
        &[
            Instruction::draw(2),
            Instruction::create_tokens(Card(5309), 1),
        ],
    )],
    ..CardRules::EMPTY
};
