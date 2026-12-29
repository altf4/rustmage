// Complete printed obligations from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::UnlessControlsSubtype("Equipment"),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Red]))
            },
            &[Instruction::create_tokens(Card(5407), 1)],
        )
    }],
    extras: &CardExtras {
        activation_subtype_discounts: &[(0, "Equipment")],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
