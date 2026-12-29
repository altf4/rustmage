const OTTER: &[Instruction] = &[Instruction::create_tokens(Card(5467), 1)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(OTTER),
        TriggeredAbility {
            condition: TriggerCondition::BecomesClassLevel(2),
            targets: one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(3),
                event: &TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::InstantSorcery,
                    ordinal: None,
                },
            },
            OTTER,
        ),
    ],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(1),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
                &[Instruction::GainClassLevel(2)],
            )
        },
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Blue])),
                &[Instruction::GainClassLevel(3)],
            )
        },
    ],
    ..CardRules::EMPTY
};
