const OPPOSING_CREATURE: TargetRule = TargetRule::OPPOSING_CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Search your library for a creature or land card, reveal it, and put it onto the battlefield tapped if it's a land or into your hand otherwise. Then shuffle.",
            targets: TargetPlan::NONE,
            program: &[Instruction::search(SearchSpec {
                filter: SearchFilter::Kinds(CREATURE_KIND | LAND_KIND),
                maximum: 1,
                destination: SearchDestination::BattlefieldIfLandElseHand,
                tapped: true,
                reveal: true,
            })],
        },
        SpellMode {
            text: "Put a +1/+1 counter on target creature you control. It deals damage equal to its power to target creature you don't control.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(OPPOSING_CREATURE),
            ]),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::power_damage(&[0], 1),
            ],
        },
        SpellMode {
            text: "Exile target artifact or enchantment.",
            targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
            program: &[Instruction::EXILE],
        },
    ]),
    ..CardRules::EMPTY
};
