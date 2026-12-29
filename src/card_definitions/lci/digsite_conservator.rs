pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::up_to(
            4,
            TargetRule::Grouped {
                base: &TargetRule::graveyard(0, TargetRelation::Any),
                constraint: TargetGroupConstraint::SameGraveyard,
            },
        ),
        program: &[Instruction::EXILE],
        sorcery: true,
        once_per_turn: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: generic(4),
                skip: 1,
            },
            Instruction::Discover(AmountValue::Fixed(4)),
        ],
    }],
    ..CardRules::EMPTY
};
