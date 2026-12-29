// Direct Oracle behavior and pinned XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::opposing_permanent(
                CREATURE_KIND | PLANESWALKER_KIND,
            )),
            TargetSpec::up_to(1, TargetRule::YOUR_CREATURE),
        ]),
        &[
            Instruction::damage(6),
            Instruction::SelectGroup(1),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
        ],
    ),
    activated: &[ActivatedAbility::cycling_with(
        generic(2),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::BasicLand,
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
