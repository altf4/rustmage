// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(7))
            },
            &[Instruction::draw(3)],
        ),
    ],
    extras: &CardExtras {
        activation_subtype_discounts: &[(1, "Town")],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
