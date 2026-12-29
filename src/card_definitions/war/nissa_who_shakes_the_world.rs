const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost::loyalty(amount),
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
            TargetPlan::up_to(
                1,
                TargetRule::Filtered {
                    base: &TargetRule::your_permanent(LAND_KIND),
                    predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
                },
            ),
            &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
                Instruction::Untap(Subject::Targets),
                Instruction::animate(
                    Subject::Targets,
                    &AnimationSpec {
                        artifact: false,
                        creature_types: AnimationCreatureTypes::Named(&["Elemental"]),
                        base: Some((0, 0)),
                        keywords: Keywords::VIGILANCE.union(Keywords::HASTE),
                        duration: AnimationDuration::Permanent,
                    },
                ),
            ],
        ),
        loyalty(
            -8,
            TargetPlan::NONE,
            &[
                Instruction::CreateEmblem(Card::from_catalogue_id(11163)),
                Instruction::search(SearchSpec {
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
