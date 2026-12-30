pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 7),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                alternatives: &[
                    ManaCost::with_symbols(0, &[ChoiceColor::White, ChoiceColor::Red]),
                    ManaCost::with_symbols(0, &[ChoiceColor::White; 2]),
                ],
                remove: Some((None, 1)),
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red; 2]))
            },
            one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
            &[
                Instruction::grow(Subject::Targets, 1, 0),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::FLYING,
                },
            ],
        )
    }],
    enters: Counters {
        plus_one: 0,
        minus_one: 2,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(3, &[ChoiceColor::White, ChoiceColor::Red]),
            ManaCost::with_symbols(3, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
