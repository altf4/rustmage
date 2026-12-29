// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsEitherSubtype("Island", "Swamp"),
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green]))
            },
            &[Instruction::surveil(2)],
        ),
    ],
    ..CardRules::EMPTY
};
