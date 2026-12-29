// Independent player and optional creature targets; the targeted player performs the search.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PLAYER),
            TargetSpec::up_to(1, TargetRule::CREATURE),
        ]),
        &[
            Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::SearchFor {
                player: PlayerSet::Targeted,
                required: false,
                spec: SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true),
            },
            Instruction::SelectGroup(1),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
        ],
    ),
    ..CardRules::EMPTY
};
