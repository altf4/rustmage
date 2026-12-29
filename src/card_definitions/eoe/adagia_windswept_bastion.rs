const STATION: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(1),
                filter: SacrificeFilter::OTHER_CREATURE,
            }),
            ..ActivationCost::ZERO
        },
        &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::Charge,
            amount: AmountValue::TappedCostCreaturePower,
        }],
    )
};

const BASE_MANA: ActivatedAbility = ActivatedAbility::TAP_WHITE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        BASE_MANA,
        STATION,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White]))
            },
            targets: one(TargetRule::your_permanent(ARTIFACT_KIND | ENCHANTMENT_KIND)),
            program: &[Instruction::copy_tokens_with(
                Subject::Targets,
                1,
                CopyExceptions {
                    add_legendary: true,
                    ..CopyExceptions::NONE
                },
            )],
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Charge,
                minimum: 12,
            },
            sorcery: true,
            ..BASE_MANA
        },
    ],
    ..CardRules::EMPTY
};
