// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsEitherSubtype("Mountain", "Forest"),
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::BLUE),
            &[Instruction::GrantNextSpellUncounterable],
        ),
    ],
    ..CardRules::EMPTY
};
