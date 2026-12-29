// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CreateTokens {
            players: PlayerSet::Each,
            token: Card(5246),
            amount: AmountValue::Fixed(1),
            tapped: false,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(2),
                event: &TriggerCondition::BattlefieldDeparture(DepartureRule {
                    kinds: ARTIFACT_KIND,
                    relation: CastRelation::Opponent,
                    ..DepartureRule::DIES
                }),
            },
            &[Instruction::draw(1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(3),
                event: &TriggerCondition::OpponentAttacked,
            },
            targets: TargetPlan::up_to(
                1,
                TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::Attacking,
                },
            ),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(StatValue::ControllerHandSize),
                power: 1,
                toughness: 1,
            }],
        },
    ],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(1),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
                &[Instruction::GainClassLevel(2)],
            )
        },
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green])),
                &[Instruction::GainClassLevel(3)],
            )
        },
    ],
    extras: &CardExtras {
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
