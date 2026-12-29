pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO.with_self_sacrifice(),
        &[Instruction::AddMana(ManaProduction::any_color(1))],
    )],
    deck_limit: None,
    ..CardRules::EMPTY
};
