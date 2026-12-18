pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
            colors: 4,
            minimum: 5,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDies {
            relation: CastRelation::You,
            other: true,
            nontoken: false,
            subtype: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayControllerLifeScaled {
                amount: AmountValue::Fixed(2),
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 1, 0, 0, 0],
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Sacrifice,
                    any: &[CostMatch::OtherKinds(1)],
                },
                filter: SacrificeFilter {
                    kinds: 1,
                    keywords: Keywords::NONE,
                    other: true,
                    source_only: false,
                    nonland: false,
                    tokens: None,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Creature),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            power: -2,
            toughness: -1,
        }],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }],
    ..CardRules::EMPTY
};
