pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    deck_limit: None,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::TAP.with_self_sacrifice(),
        &[Instruction::AddMana(ManaProduction::any_color(1))],
    )],
    ..CardRules::EMPTY
};
