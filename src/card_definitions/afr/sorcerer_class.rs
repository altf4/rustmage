pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Draw(PlayerSet::Controller, 2),
                Instruction::Discard(PlayerSet::Controller, 2),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(3),
                event: &TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::InstantSorcery,
                    ordinal: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CastSpellDamagePlayersScaled(
                PlayerSet::Opponent,
                AmountValue::Stat(StatValue::InstantSorcerySpellsCastThisTurn),
            )],
        },
    ],
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::ClassLevelExactly(1),
            cost: ActivationCost {
                colored: [0, 1, 0, 1, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainClassLevel(2)],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::ClassLevelExactly(2),
            cost: ActivationCost {
                generic: 3,
                colored: [0, 1, 0, 1, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainClassLevel(3)],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ConditionalControlledPermanentTapMana {
                kinds: 1,
                condition: StatValue::SourceClassLevelAtLeast(2),
                production: ManaProduction::Tagged {
                    production: &ManaProduction::Choice {
                        mask: 10,
                        amount: 1,
                    },
                    quality: &ManaQuality {
                        restriction: ManaRestriction::InstantSorceryOrClassLevel,
                        spell_bonus: ManaSpellBonus::None,
                        retention: ManaRetention::Step,
                    },
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
