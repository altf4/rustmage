pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
        },
        &[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            1,
            0,
        )],
    )],
    ..CardRules::EMPTY
};
