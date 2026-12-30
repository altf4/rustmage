// Complete typed behavior from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    keywords: Keywords::MENACE,
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        3,
        &[ChoiceColor::Black; 2],
    ))],
    triggers: &[
        TriggeredAbility::attacks(&[
            Instruction::may_sacrifice(SacrificeFilter::OTHER_CREATURE, 1),
            Instruction::Reflexive { ability: 1 },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::DESTROY],
        },
    ],
    ..CardRules::EMPTY
};
