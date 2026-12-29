pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        adventure_identity: Some("Oakhame Ranger // Bring Back"),
        adventure_spell: Some(Card::from_catalogue_id(10579)),
        cost_alternatives: &[
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::White,
                    ChoiceColor::White,
                    ChoiceColor::White,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::White,
                    ChoiceColor::White,
                    ChoiceColor::Green,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::White,
                    ChoiceColor::Green,
                    ChoiceColor::Green,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::Green; 4]),
        ],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::tap(&[Instruction::grow_group(
        BattlefieldGroup::YOUR_CREATURES,
        1,
        1,
    )])],
    ..CardRules::EMPTY
};
