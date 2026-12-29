// Whole Oracle: actual optional payment precedes independent targeted reanimation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility::attacks(&[
            Instruction::MayPayMana {
                cost: ManaCost::with_symbols(3, &[ChoiceColor::Black]),
                skip: 1,
            },
            Instruction::Reflexive { ability: 1 },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::ReturnTargetAttackingWithCounter(
                CounterKind::Finality,
            )],
        },
    ],
    ..CardRules::EMPTY
};
