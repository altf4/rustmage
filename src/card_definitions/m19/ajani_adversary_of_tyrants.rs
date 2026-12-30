pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(2, TargetRule::CREATURE),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        ),
        ActivatedAbility::loyalty(
            -2,
            one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                max_mana: 2,
                ..ObjectTarget::YOUR_GRAVEYARD
            })),
            &[Instruction::return_targets(ReturnSpec::OWNER)],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(11895))],
        ),
    ],
    ..CardRules::EMPTY
};
