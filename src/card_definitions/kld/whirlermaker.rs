pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(4)),
        &[Instruction::create_tokens(Card::from_catalogue_id(5266), 1)],
    )],
    ..CardRules::EMPTY
};
