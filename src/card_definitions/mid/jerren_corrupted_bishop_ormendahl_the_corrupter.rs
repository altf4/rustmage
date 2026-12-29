pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersOrOtherControlledNontokenSubtypeDies("Human"),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::lose_life(1),
                Instruction::create_tokens(Card::from_catalogue_id(5254), 1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Expression {
                    value: StatValue::ControllerLife,
                    minimum: Some(13),
                    maximum: Some(13),
                },
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayMana {
                    cost: ManaCost {
                        generic: 4,
                        colored: [0, 0, 2, 0, 0, 0],
                    },
                    skip: 1,
                },
                Instruction::TransformSource,
            ],
        },
    ],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 2,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: false,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(0),
            predicate: &TargetPredicate::Subtype("Human"),
        }),
        program: &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::LIFELINK,
        }],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
    }],
    ..CardRules::EMPTY
};
