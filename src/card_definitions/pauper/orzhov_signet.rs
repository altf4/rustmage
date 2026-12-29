pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::AddMana(ManaProduction::Fixed([
            1, 0, 1, 0, 0, 0,
        ]))],
    )],
    ..CardRules::EMPTY
};
