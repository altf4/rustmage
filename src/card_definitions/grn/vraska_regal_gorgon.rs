// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::MENACE,
                },
            ],
        ),
        ActivatedAbility::loyalty(-3, one(TargetRule::CREATURE), &[Instruction::DESTROY]),
        ActivatedAbility::loyalty(
            -10,
            TargetPlan::NONE,
            &[
                Instruction::affect_group(
                    BattlefieldGroup::YOUR_CREATURES,
                    BattlefieldGroupEffect::GrantAndRemember(Keywords::NONE),
                ),
                Instruction::PutRememberedPermanentCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                        CREATURE_KIND,
                    ))),
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
