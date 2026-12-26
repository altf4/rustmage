const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            1,
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Filtered {
                    base: &TargetRule::Object {
                        zone: TargetZone::Battlefield,
                        kinds: 2,
                        relation: 0,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    predicate: &TargetPredicate::WithoutKinds(1),
                },
                min: 0,
                max: 1,
            }),
            &[
                Instruction::PutCounters {
                    subject: Subject::Targets,
                    kind: CounterKind::PlusOne,
                    amount: 3,
                },
                Instruction::Untap,
                Instruction::AnimateTargets(AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Elemental"]),
                    base: Some((0, 0)),
                    keywords: Keywords::VIGILANCE.union(Keywords::HASTE),
                    duration: AnimationDuration::Permanent,
                }),
            ],
        ),
        loyalty(
            -8,
            TargetPlan::NONE,
            &[
                Instruction::CreateEmblem(Card::from_catalogue_id(11163)),
                Instruction::Search(SearchSpec {
                    filter: SearchFilter::AllOf(&[
                        SearchFilter::Land,
                        SearchFilter::Subtype("Forest"),
                    ]),
                    maximum: u64::MAX,
                    destination: SearchDestination::Battlefield,
                    tapped: true,
                    reveal: true,
                }),
            ],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledLandSubtypeTapManaBonus {
            land_type: BasicLandType::Forest,
            mana: [0, 0, 0, 0, 1, 0],
        }],
    }],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
