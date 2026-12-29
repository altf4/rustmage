pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(1)),
        &[Instruction::AddMana(ManaProduction::Fixed([
            1, 1, 0, 0, 0, 0,
        ]))],
    )],
    ..CardRules::EMPTY
};
