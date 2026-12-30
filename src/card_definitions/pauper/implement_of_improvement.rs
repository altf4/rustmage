pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::dies(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::WHITE).with_self_sacrifice(),
        &[Instruction::gain_life(2)],
    )],
    ..CardRules::EMPTY
};
