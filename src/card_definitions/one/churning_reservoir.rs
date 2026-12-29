const OIL_TARGET: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Object(ObjectTarget {
        kinds: 1 | 16,
        other: true,
        ..ObjectTarget::YOURS
    }),
    predicate: &TargetPredicate::Nontoken,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(OIL_TARGET),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::Oil,
            1,
        )],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::StatAtLeast {
            value: StatValue::NamedCounterRemovedOrPermanentSentToGraveyard(CounterKind::Oil),
            minimum: 1,
        },
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5343), 1)],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
