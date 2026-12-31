pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    keywords: Keywords::FLYING,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
            &[Instruction::damage_group(
                BattlefieldGroup::CREATURES_WITHOUT_FLYING,
                AmountValue::Fixed(1),
            )],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
            &[Instruction::damage_group(
                BattlefieldGroup::Creatures(&[CreatureFilter {
                    other: true,
                    keyword: Keywords::FLYING,
                    ..CreatureFilter::ANY
                }]),
                AmountValue::Fixed(1),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
