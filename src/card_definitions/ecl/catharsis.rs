pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersManaSpent {
                color: 0,
                minimum: 2,
            },
            &[Instruction::create_tokens(Card(5306), 2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersManaSpent {
                color: 3,
                minimum: 2,
            },
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::HASTE,
                },
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEvokedEnters,
            &[Instruction::SacrificeSourceByController],
        ),
    ],
    extras: &CardExtras {
        evoke_costs: &[
            ManaCost::with_symbols(0, &[ChoiceColor::Red; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::White, ChoiceColor::Red]),
            ManaCost::with_symbols(0, &[ChoiceColor::White; 2]),
        ],
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::White, ChoiceColor::Red]),
            ManaCost::with_symbols(4, &[ChoiceColor::White; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::Red; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::White, ChoiceColor::Red]),
            ManaCost::with_symbols(0, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
