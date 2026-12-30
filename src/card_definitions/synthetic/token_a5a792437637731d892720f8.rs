pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)).with_self_sacrifice(),
        &[Instruction::draw(1)],
    )],
    deck_limit: None,
    ..CardRules::EMPTY
};
