pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::mill(PlayerSet::Controller, 2)]),
        TriggeredAbility {
            condition: TriggerCondition::CastFromOwnGraveyard(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: None,
            }),
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
        },
    ],
    extras: &CardExtras {
        disturb_cost: Some(ManaCost::with_symbols(
            1,
            &[ChoiceColor::White, ChoiceColor::Blue],
        )),
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
