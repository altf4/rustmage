pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(1)])],
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)),
            &[Instruction::AddMana(ManaProduction::Choice {
                mask: colors::BLUE | colors::BLACK | colors::RED,
                amount: 1,
            })],
        ),
    ],
    ..CardRules::EMPTY
};
