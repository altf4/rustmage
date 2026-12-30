pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::WHITE).with_self_sacrifice(),
        &[Instruction::gain_life(3)],
    )],

    ..CardRules::EMPTY
};
