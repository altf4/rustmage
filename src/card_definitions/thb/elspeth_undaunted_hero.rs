const fn loyalty(
    change: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(change),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }
}

const TEAM: CreatureFilter = CreatureFilter {
    relation: 0,
    other: false,
    subtype: None,
    keyword: Keywords::NONE,
    attacking: false,
    tokens: None,
    artifact: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            2,
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 2,
            }),
            &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        ),
        loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::SearchLibraryAndOrGraveyardToBattlefield(
                SearchFilter::Name("Sunlit Hoplite"),
            )],
        ),
        loyalty(
            -8,
            TargetPlan::NONE,
            &[
                Instruction::GrantCreatures {
                    filter: TEAM,
                    keywords: Keywords::FLYING,
                },
                Instruction::GrowCreaturesScaled {
                    filter: TEAM,
                    excluding_subtype: None,
                    amount: AmountValue::Devotion(ChoiceColor::White),
                    power: 1,
                    toughness: 1,
                },
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
