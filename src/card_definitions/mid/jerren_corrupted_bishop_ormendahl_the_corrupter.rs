pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrOtherControlledNontokenSubtypeDies("Human"),
            &[
                Instruction::lose_life(1),
                Instruction::create_tokens(Card::from_catalogue_id(5254), 1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::exactly(StatValue::ControllerLife, 13),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost::with_symbols(
                        4,
                        &[ChoiceColor::Black; 2],
                    ))],
                    1,
                ),
                Instruction::TransformSource,
            ],
        ),
    ],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)),
        one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(0),
            predicate: &TargetPredicate::Subtype("Human"),
        }),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::LIFELINK,
        }],
    )],
    ..CardRules::EMPTY
};
