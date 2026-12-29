pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5267),
        2,
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::WHITE).with_self_sacrifice(),
        &[Instruction::gain_life(3)],
    )],
    ..CardRules::EMPTY
};
