pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersManaSpent {
                color: 3,
                minimum: 2,
            },
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(3)],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersManaSpent {
                color: 4,
                minimum: 2,
            },
            &[
                Instruction::search(SearchSpec::reveal_to_hand(SearchFilter::Land, 1)),
                Instruction::gain_life(2),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEvokedEnters,
            &[Instruction::SacrificeSourceByController],
        ),
    ],
    extras: &CardExtras {
        evoke_costs: &[
            ManaCost::with_symbols(0, &[ChoiceColor::Green; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::Red, ChoiceColor::Green]),
            ManaCost::with_symbols(0, &[ChoiceColor::Red; 2]),
        ],
        cost_alternatives: &[
            ManaCost::with_symbols(3, &[ChoiceColor::Red, ChoiceColor::Green]),
            ManaCost::with_symbols(3, &[ChoiceColor::Red; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::Green; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::Red, ChoiceColor::Green]),
            ManaCost::with_symbols(0, &[ChoiceColor::Red; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
