const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsEitherSubtype("Swamp", "Forest"),
    activated: &[ActivatedAbility {
        cost: ActivationCost::TAP,
        program: &[Instruction::AddMana(ManaProduction::Choice {
            mask: colors::BLACK | colors::GREEN,
            amount: 1,
        })],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
