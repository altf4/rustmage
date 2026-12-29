pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
            },
            &[Instruction::scry(2)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
            },
            &[
                Instruction::ExileTopLibrary {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(1),
                    result: LibraryExile::Remember,
                },
                Instruction::IfExiledLibraryCard {
                    land: false,
                    skip: 1,
                },
                Instruction::ReflexiveWithTargetLimit {
                    ability: 0,
                    limit: AmountValue::RememberedExileManaValue,
                },
                Instruction::GrantLimitedExilePlays {
                    limit: 1,
                    next_turn: false,
                    life_instead_of_mana: false,
                },
            ],
        ),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage_amount(
            AmountValue::ReflexiveTargetLimit,
        )],
    }],
    ..CardRules::EMPTY
};
