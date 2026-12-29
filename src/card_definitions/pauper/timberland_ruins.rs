pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility::untargeted(
            ActivationCost::TAP.with_self_sacrifice(),
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
    ],
    ..CardRules::EMPTY
};
