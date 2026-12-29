// Direct Oracle behavior and pinned XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
            TargetSpec::up_to(1, TargetRule::OPPOSING_CREATURE),
        ]),
        program: &[Instruction::Fight {
            source: 0,
            recipient: 1,
        }],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(6)),
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Nonlegendary,
        }),
        &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
