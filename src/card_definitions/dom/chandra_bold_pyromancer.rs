pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            one(TargetRule::PLAYER),
            &[
                Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 2)),
                Instruction::damage(2),
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::CREATURE_OR_PLANESWALKER),
            &[Instruction::damage(3)],
        ),
        ActivatedAbility::loyalty(
            -7,
            one(TargetRule::PLAYER),
            &[Instruction::DamageTargetAndPermanents {
                target_group: 0,
                player_group: 0,
                target_amount: 10,
                permanent_amount: 10,
                kinds: CREATURE_KIND | PLANESWALKER_KIND,
                excluded_kinds: 0,
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
