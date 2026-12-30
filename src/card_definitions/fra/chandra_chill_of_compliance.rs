// Authored from complete pinned Oracle and XMage; gated pending validation.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::ArrangeLibrary {
                player: PlayerSet::Controller,
                operation: LibraryArrangement::ReturnSurveilledNoncreatureNonland,
                amount: AmountValue::Fixed(1),
            }],
        ),
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::colored(ChoiceColor::Blue, 1),
                quality: &ManaQuality::restricted(ManaRestriction::NoncreatureSpell),
            })],
        ),
        ActivatedAbility::loyalty(
            0,
            one(TargetRule::ARTIFACT_OR_CREATURE),
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::Tap(Subject::Targets),
                Instruction::PutCounters {
                    subject: Subject::Targets,
                    kind: CounterKind::Stun,
                    amount: AmountValue::ChosenX,
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card(5466))],
        ),
    ],
    ..CardRules::EMPTY
};
