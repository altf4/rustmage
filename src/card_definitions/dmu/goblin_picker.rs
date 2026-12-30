pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana_and_tap(ManaCost::RED)
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
