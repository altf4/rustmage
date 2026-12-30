pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::TAP,
        &[Instruction::AddMana(ManaProduction::GraveyardCardColors)],
    )],
    ..CardRules::EMPTY
};
