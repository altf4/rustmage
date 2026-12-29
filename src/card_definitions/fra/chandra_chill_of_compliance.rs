// Authored from complete pinned Oracle and XMage; gated pending validation.
const fn loyalty(n: i32) -> ActivationCost {
    ActivationCost {
        colored: [0; 6],
        generic: 0,
        alternatives: &[],
        additional: None,
        mana_component: false,
        tap: false,
        sacrifice: false,
        exile_self: false,
        discard: false,
        life: 0,
        remove: None,
        loyalty: Some(n),
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(1),
                &[Instruction::ArrangeLibrary {
                    player: PlayerSet::Controller,
                    operation: LibraryArrangement::ReturnSurveilledNoncreatureNonland,
                    amount: AmountValue::Fixed(1),
                }],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(1),
                &[Instruction::AddMana(ManaProduction::Tagged {
                    production: &ManaProduction::colored(ChoiceColor::Blue, 1),
                    quality: &ManaQuality::restricted(ManaRestriction::NoncreatureSpell),
                })],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                loyalty(0),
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
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(loyalty(-6), &[Instruction::CreateEmblem(Card(5466))])
        },
    ],
    ..CardRules::EMPTY
};
