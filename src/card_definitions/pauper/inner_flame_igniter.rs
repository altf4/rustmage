pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),

    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
        &[
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 1, 0),
            Instruction::IfThisAbilityResolutionNumber { number: 3, skip: 1 },
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::FIRST_STRIKE),
        ],
    )],

    ..CardRules::EMPTY
};
