// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::opposing_permanent(0),
                predicate: &TargetPredicate::OwnedByController,
            }),
            program: &[Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfTurnedFaceUp,
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::OPPONENT),
                TargetSpec::up_to(usize::MAX, TargetRule::your_permanent(0)),
            ]),
            program: &[
                Instruction::GainControlRememberCount {
                    subject: Subject::Targets,
                    controller: PlayerSet::Targeted,
                },
                Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
            ],
        },
    ],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 1,
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
