const HASTE_GRANT: KeywordGrant = KeywordGrant::matching(CreatureFilter::YOURS, Keywords::HASTE)
    .when(StatValue::SourceClassLevelAtLeast(3));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::ClassLevelAtLeast(2),
            event: &TriggerCondition::YouRolledDice,
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[
            Instruction::grow(Subject::Targets, 2, 0),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::MENACE,
            },
        ],
    }],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(1),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
                &[Instruction::GainClassLevel(2)],
            )
        },
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
                &[Instruction::GainClassLevel(3)],
            )
        },
    ],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::RollExtraDieIgnoreLowest],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(HASTE_GRANT)],
        },
    ],

    ..CardRules::EMPTY
};
