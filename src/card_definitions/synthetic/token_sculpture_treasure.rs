// Pinned Sculpture Treasure token.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::TAP.with_self_sacrifice(),
        &[Instruction::AddMana(ManaProduction::any_color(1))],
    )],
    deck_limit: None,
    ..CardRules::EMPTY
};
