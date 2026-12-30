pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::dies(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::BLUE).with_self_sacrifice(),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
