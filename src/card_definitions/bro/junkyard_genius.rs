pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::create_tapped_tokens(Card::from_catalogue_id(6972), 1),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                ..SacrificeFilter::OTHER_CREATURE
            })),
            ..ActivationCost::mana(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Black, ChoiceColor::Red],
            ))
        },
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_OTHER_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 0,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::MENACE.union(Keywords::HASTE),
            },
        )],
    )],
    ..CardRules::EMPTY
};
