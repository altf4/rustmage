const OIL_TARGET: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Object(ObjectTarget {
        kinds: CREATURE_KIND | ARTIFACT_KIND,
        other: true,
        ..ObjectTarget::YOURS
    }),
    predicate: &TargetPredicate::Nontoken,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: one(OIL_TARGET),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::Oil,
            1,
        )],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::NamedCounterRemovedOrPermanentSentToGraveyard(CounterKind::Oil),
            1,
        ),
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(5343), 1)],
        )
    }],
    ..CardRules::EMPTY
};
