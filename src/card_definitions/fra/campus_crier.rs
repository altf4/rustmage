// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(generic(1))
            },
            &[
                Instruction::EnsureJaceToken,
                Instruction::EmpowerJace(AmountValue::Fixed(2)),
            ],
        )
    }],
    ..CardRules::EMPTY
};
