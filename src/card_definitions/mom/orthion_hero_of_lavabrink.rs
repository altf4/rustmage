const COPY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
        },
        one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        &[
            Instruction::CreateTargetCopiesWithPermanentKeywordsAndDelayedSacrifice {
                amount: 1,
                keywords: Keywords::HASTE,
            },
        ],
    )
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        COPY,
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 0, 3, 0, 0],
                generic: 6,
                ..COPY.cost
            },
            program: &[
                Instruction::CreateTargetCopiesWithPermanentKeywordsAndDelayedSacrifice {
                    amount: 5,
                    keywords: Keywords::HASTE,
                },
            ],
            ..COPY
        },
    ],
    ..CardRules::EMPTY
};
