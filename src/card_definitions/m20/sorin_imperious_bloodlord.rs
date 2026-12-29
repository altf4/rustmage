const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        sorcery: true,
        once_per_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            1,
            one(TargetRule::YOUR_CREATURE),
            &[
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
                },
                Instruction::IfSubjectSubtype {
                    subject: Subject::Targets,
                    subtype: "Vampire",
                    skip: 1,
                },
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            ],
        ),
        loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::may_sacrifice(
                    SacrificeFilter {
                        subtype: Some("Vampire"),
                        ..SacrificeFilter::ANY
                    },
                    1,
                ),
                Instruction::Reflexive { ability: 0 },
            ],
        ),
        loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::PutHandFiltered {
                filter: SearchFilter::AllOf(&[
                    SearchFilter::Creature,
                    SearchFilter::Subtype("Vampire"),
                ]),
                skip: 0,
            }],
        ),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(3), Instruction::gain_life(3)],
    }],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
