pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility::enters(&[Instruction::scry(1)])],
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)),
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
    ],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
