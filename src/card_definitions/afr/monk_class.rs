const DISCOUNT: SpellReduction = SpellReduction {
    filter: CastFilter::Any,
    source_only: false,
    turn: CostTurn::Any,
    guard: StepGuard::exactly(StatValue::SpellsCastThisTurn, 1),
    amount: SpellReductionAmount::Fixed(1),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BecomesClassLevel(2),
            targets: TargetPlan::up_to(1, TargetRule::NONLAND_PERMANENT),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(3),
                event: &TriggerCondition::YOUR_UPKEEP,
            },
            &[Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Grant(ExileGrant {
                    recipient: ExileRecipient::Owner,
                    ..ExileGrant::cast(ExileWindow::AfterCastingSpell)
                }),
            }],
        ),
    ],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(1),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::White, ChoiceColor::Blue],
                )),
                &[Instruction::GainClassLevel(2)],
            )
        },
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(
                    1,
                    &[ChoiceColor::White, ChoiceColor::Blue],
                )),
                &[Instruction::GainClassLevel(3)],
            )
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(DISCOUNT)],
    }],

    ..CardRules::EMPTY
};
