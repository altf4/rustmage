pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::attacks(&[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::White],
                ))],
                1,
            ),
            Instruction::Reflexive { ability: 1 },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
        },
    ],
    ..CardRules::EMPTY
};
