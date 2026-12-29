pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::BLUE),
        &[Instruction::AddMana(ManaProduction::colorless(3))],
    )],
    ..CardRules::EMPTY
};
