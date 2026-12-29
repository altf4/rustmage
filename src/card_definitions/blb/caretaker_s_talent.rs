pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::TokensEnterYou),
            &[Instruction::draw(1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::BecomesClassLevel(2),
            targets: one(TargetRule::Filtered {
                base: &TargetRule::your_permanent(0),
                predicate: &TargetPredicate::Token,
            }),
            program: &[Instruction::CreateCopyToken {
                subject: Subject::Targets,
                amount: 1,
            }],
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupScaling {
            filters: &[CreatureFilter {
                tokens: Some(true),
                ..CreatureFilter::YOURS
            }],
            value: StatValue::SourceClassLevelAtLeast(3),
            stats: Stats {
                power: 2,
                toughness: 2,
            },
        }],
    }],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(1),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White])),
                &[Instruction::GainClassLevel(2)],
            )
        },
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White])),
                &[Instruction::GainClassLevel(3)],
            )
        },
    ],
    ..CardRules::EMPTY
};
