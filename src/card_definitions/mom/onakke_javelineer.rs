// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::REACH,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Union(&[TargetRule::PLAYER, TargetRule::BATTLE])),
        &[Instruction::damage(2)],
    )],
    ..CardRules::EMPTY
};
