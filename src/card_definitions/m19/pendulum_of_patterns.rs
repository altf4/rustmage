pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(3)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(5)).with_self_sacrifice(),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
