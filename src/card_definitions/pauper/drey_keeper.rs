pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card::from_catalogue_id(5304),
        2,
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black])),
        &[Instruction::affect_group(
            BattlefieldGroup::Creatures(&[CreatureFilter::YOURS.with_subtype("Squirrel")]),
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 0,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::MENACE,
            },
        )],
    )],
    ..CardRules::EMPTY
};
