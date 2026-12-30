pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility::attacks(&[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    3,
                    &[ChoiceColor::Black],
                ))],
                1,
            ),
            Instruction::Reflexive { ability: 1 },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::ReturnGraveyardTargetsWithCreatureTypes(&[
                "Phyrexian",
            ])],
        },
    ],
    ..CardRules::EMPTY
};
