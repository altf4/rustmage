pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
            &[Instruction::grow_group(
                BattlefieldGroup::ControlledPermanents(&[ControlledPermanentFilter {
                    all_kinds: CREATURE_KIND | ARTIFACT_KIND,
                    ..ControlledPermanentFilter::ANY
                }]),
                1,
                0,
            )],
        ),
        ActivatedAbility::unearth(ManaCost::with_symbols(3, &[ChoiceColor::Red; 2])),
    ],
    ..CardRules::EMPTY
};
