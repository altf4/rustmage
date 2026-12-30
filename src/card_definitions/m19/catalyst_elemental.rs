// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO.with_self_sacrifice(),
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Red,
            2,
        ))],
    )],
    ..CardRules::EMPTY
};
