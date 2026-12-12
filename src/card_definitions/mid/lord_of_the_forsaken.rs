pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 0,
                colored: [0, 0, 1, 0, 0, 0],
                mana_component: true,
                tap: false,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Sacrifice,
                    filter: SacrificeFilter {
                        kinds: 1,
                        keywords: Keywords::NONE,
                        nonland: false,
                        source_only: false,
                        other: true,
                        subtype: None,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                    },
                }),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            })),
            program: &[Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(3))],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
            guard: ActivationGuard::Always,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 0,
                colored: [0, 0, 0, 0, 0, 0],
                mana_component: false,
                tap: false,
                life: 1,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed([0, 0, 0, 0, 0, 1]),
                quality: &ManaQuality {
                    restriction: ManaRestriction::CastFromOwnGraveyard,
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            })],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
            guard: ActivationGuard::Always,
        },
    ],
    ..CardRules::EMPTY
};
