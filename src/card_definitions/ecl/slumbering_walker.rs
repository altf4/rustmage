// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 7),
    enters: Counters {
        minus_one: 2,
        plus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::MayRemoveAnySourceCounterReflexive(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(1),
                predicate: &TargetPredicate::PowerAtMost(2),
            }),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
        },
    ],
    ..CardRules::EMPTY
};
