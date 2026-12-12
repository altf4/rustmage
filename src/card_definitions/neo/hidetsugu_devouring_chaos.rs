pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 0,
                colored: [0, 0, 1, 0, 0, 0],
                mana_component: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Sacrifice,
                    filter: SacrificeFilter {
                        kinds: 1,
                        other: false,
                        keywords: Keywords::NONE,
                        nonland: false,
                        source_only: false,
                        tokens: None,
                        subtype: None,
                        artifact_enchantment_or_token: false,
                    },
                }),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Scry(2)],
            guard: ActivationGuard::Always,
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 2,
                colored: [0, 0, 0, 1, 0, 0],
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ExileTopLibraryRemember {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(1),
                },
                Instruction::IfExiledLibraryCard {
                    land: false,
                    skip: 1,
                },
                Instruction::ReflexiveWithTargetLimit {
                    ability: 0,
                    limit: AmountValue::RememberedExileManaValue,
                },
                Instruction::GrantLimitedExilePlays {
                    limit: 1,
                    next_turn: false,
                    life_instead_of_mana: false,
                },
            ],
            guard: ActivationGuard::Always,
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::Any),
        program: &[Instruction::DamageScaled(AmountValue::ReflexiveTargetLimit)],
    }],
    ..CardRules::EMPTY
};
