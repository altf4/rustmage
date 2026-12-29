// Direct typed rules from pinned Oracle and XMage; gated pending integration.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::EnsureJaceToken,
        Instruction::EmpowerJace(AmountValue::Fixed(3)),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::BLUE).with_self_sacrifice(),
        &[Instruction::GrantNextSpellUncounterable],
    )],
    ..CardRules::EMPTY
};
