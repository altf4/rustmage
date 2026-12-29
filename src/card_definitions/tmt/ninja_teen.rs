// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: CREATURE_KIND,
            relation: CastRelation::You,
            ..DepartureRule::ANY
        }),
        &[Instruction::LoseLife(
            PlayerSet::Opponent,
            AmountValue::Fixed(1),
        )],
    )],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(1),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
                &[Instruction::GainClassLevel(2)],
            )
        },
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
                &[Instruction::GainClassLevel(3)],
            )
        },
    ],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupScaling {
                filters: &[CreatureFilter::YOURS],
                value: StatValue::SourceClassLevelAtLeast(2),
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::matching(CreatureFilter::YOURS, Keywords::MENACE)
                    .when(StatValue::SourceClassLevelAtLeast(2)),
            )],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::GrantGraveyardCreatureSneak {
                    minimum_class_level: 3,
                    cost: ManaCost::with_symbols(3, &[ChoiceColor::Black]),
                },
                StaticAbilityFragment::CastGraveyardCreaturesUsingSneak {
                    minimum_class_level: 3,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
