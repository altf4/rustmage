// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(1)),
        one(TargetRule::Any),
        &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::PermanentsSacrificedThisTurn,
        ))],
    )],
    ..CardRules::EMPTY
};
