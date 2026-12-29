pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
            &[Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::HASTE,
            )],
        ),
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::ControlledAttackingModifiedCreatures, 1),
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red; 2])),
                &[Instruction::create_tokens(Card::from_catalogue_id(7497), 1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
