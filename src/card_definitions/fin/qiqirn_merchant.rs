// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)),
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(7)).with_self_sacrifice(),
            &[Instruction::draw(3)],
        ),
    ],
    extras: &CardExtras {
        activation_subtype_discounts: &[(1, "Town")],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
