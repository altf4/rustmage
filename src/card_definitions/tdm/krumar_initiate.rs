// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
            },
            &[
                Instruction::ActivationX,
                Instruction::ActivationLifeX,
                Instruction::Endure {
                    recipient: EndureRecipient::Source,
                    amount: AmountValue::ChosenX,
                    token: Card(5243),
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
