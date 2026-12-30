// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::BLACK),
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
