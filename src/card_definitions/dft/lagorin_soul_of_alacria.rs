// Saddled attacks may choose zero, one or two Mounts/Vehicles of either controller.
const PERMANENT: TargetRule = TargetRule::PERMANENT;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksWhileSaddled,
        targets: TargetPlan::up_to(
            2,
            TargetRule::Union(&[
                TargetRule::Filtered {
                    base: &PERMANENT,
                    predicate: &TargetPredicate::Subtype("Mount"),
                },
                TargetRule::Filtered {
                    base: &PERMANENT,
                    predicate: &TargetPredicate::Subtype("Vehicle"),
                },
            ]),
        ),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[Instruction::BecomeSaddled { minimum: 1 }],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
