pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility::untargeted(
            ActivationCost::TAP.with_self_sacrifice(),
            &[Instruction::AddMana(ManaProduction::Fixed([
                0, 1, 0, 1, 0, 0,
            ]))],
        ),
    ],
    ..CardRules::EMPTY
};
