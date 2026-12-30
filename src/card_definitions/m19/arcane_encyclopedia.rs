pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(3)),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
