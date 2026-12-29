// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(LAND_KIND)),
        &[
            Instruction::AnimateEarthbendTargets,
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::RegisterEarthbendReturn,
            Instruction::Reflexive { ability: 0 },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        program: &[Instruction::Fight {
            source: 0,
            recipient: 1,
        }],
    }],
    ..CardRules::EMPTY
};
