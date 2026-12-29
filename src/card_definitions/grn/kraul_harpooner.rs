// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::OPPOSING_CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            },
        ),
        program: &[
            Instruction::Grow {
                subject: Subject::Source,
                amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                    CREATURE_KIND,
                ))),
                power: 1,
                toughness: 0,
            },
            Instruction::If {
                guard: StepGuard::SourceCreature,
                skip: 2,
            },
            Instruction::may_if(OptionalCondition::TargetGroupsPresent(&[0]), 1),
            Instruction::FightSource,
        ],
    }],
    ..CardRules::EMPTY
};
