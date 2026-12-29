pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::MENACE,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                life: 1,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
            one(TargetRule::CREATURE),
            &[
                Instruction::grow(Subject::Targets, 2, 0),
                Instruction::IfActivationManaSpent {
                    condition: ActivationManaCondition::Treasure,
                    skip: 1,
                },
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::DEATHTOUCH,
                },
            ],
        ),
    ],

    ..CardRules::EMPTY
};
