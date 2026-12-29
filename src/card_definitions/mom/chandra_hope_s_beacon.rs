// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        }),
        &[Instruction::COPY_SPELL],
    )],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(2),
                &[Instruction::AddMana(ManaProduction::Combination {
                    mask: colors::ALL,
                    amount: 2,
                })],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[
                    Instruction::ExileTopLibrary {
                        players: PlayerSet::Controller,
                        amount: AmountValue::Fixed(5),
                        result: LibraryExile::Remember,
                    },
                    Instruction::GrantRememberedExileSpellAllowance,
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(0),
                TargetPlan::up_to(2, TargetRule::Any),
                &[
                    Instruction::SourceCounterCost {
                        kind: CounterKind::Loyalty,
                    },
                    Instruction::damage_amount(AmountValue::ChosenX),
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
