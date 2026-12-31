pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::AllOf(&[SearchFilter::Creature, SearchFilter::Subtype("Ally")]),
            1,
        )),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            0,
            &[
                ChoiceColor::White,
                ChoiceColor::Blue,
                ChoiceColor::Black,
                ChoiceColor::Red,
                ChoiceColor::Green,
            ],
        )),
        &[Instruction::affect_group(
            BattlefieldGroup::Creatures(&[CreatureFilter::YOURS.with_subtype("Ally")]),
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 1,
                amount: AmountValue::Stat(StatValue::Colors(CountFilter {
                    subtype: Some("Ally"),
                    ..CountFilter::controlled(CREATURE_KIND)
                })),
                keywords: Keywords::NONE,
            },
        )],
    )],
    ..CardRules::EMPTY
};
