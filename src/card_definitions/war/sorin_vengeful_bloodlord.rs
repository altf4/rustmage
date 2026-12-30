pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            2,
            one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
            &[Instruction::damage(1)],
        ),
        ActivatedAbility::loyalty(
            0,
            one(TargetRule::ManaValueExactly {
                base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                amount: AmountValue::ChosenX,
                value: None,
            }),
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::ReturnGraveyardTargetsWithCreatureTypes(&["Vampire"]),
            ],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::controlled(1 | 64, false, Keywords::LIFELINK).during_your_turn(),
        )],
    }],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
