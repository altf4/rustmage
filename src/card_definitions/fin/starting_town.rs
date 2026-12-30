// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::DuringFirstThreeTurns,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 1,
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
    ],
    ..CardRules::EMPTY
};
