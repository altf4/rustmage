// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::mill(PlayerSet::Controller, 2),
            Instruction::draw(2),
            Instruction::discard(2),
        ]),
        TriggeredAbility {
            condition: TriggerCondition::BecomesClassLevel(2),
            targets: TargetPlan::up_to(2, TargetRule::in_your_graveyard(ARTIFACT_KIND)),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility {
            condition: TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(3),
                event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            },
            targets: one(TargetRule::your_permanent(ARTIFACT_KIND)),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
                Instruction::AnimateNoncreatureTargets(AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Robot"]),
                    base: Some((0, 0)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::Permanent,
                }),
            ],
        },
    ],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(1),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
                &[Instruction::GainClassLevel(2)],
            )
        },
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Blue])),
                &[Instruction::GainClassLevel(3)],
            )
        },
    ],
    extras: &CardExtras {
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
