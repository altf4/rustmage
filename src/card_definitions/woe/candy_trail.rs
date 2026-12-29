pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(2)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(2)).with_self_sacrifice(),
        &[Instruction::gain_life(3), Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
